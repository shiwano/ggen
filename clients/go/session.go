package ggen

import (
	"bufio"
	"bytes"
	"context"
	"crypto/rand"
	"encoding/json"
	"fmt"
	"io"
	"os"
	"os/exec"
	"strings"
	"sync"
	"time"
)

const (
	stderrTail = 16 * 1024
	// maxLineBytes is the default --max-job-bytes of `ggen session`.
	maxLineBytes = 16 << 20
)

// session is one `ggen session` process and the JSON lines exchanged with it.
type session struct {
	binary  string
	cmd     *exec.Cmd
	stdin   io.WriteCloser
	backend string
	stderr  *tail
	ready   chan error
	done    chan struct{}
	// provisions takes the provision events until startSession returns and closes starting.
	provisions chan Provision
	starting   chan struct{}

	mu      sync.Mutex
	pending map[string]*job
	queries map[string]chan answer
	closing bool
	exitErr *Error

	outMu   sync.Mutex
	outbox  [][]byte
	outEnd  bool
	outWake chan struct{}
}

type answer struct {
	health *Health
	err    error
}

type event struct {
	Type          string          `json:"type"`
	ID            string          `json:"id"`
	Health        *Health         `json:"health"`
	Error         *errorDetail    `json:"error"`
	Status        string          `json:"status"`
	QueuePosition *int            `json:"queuePosition"`
	Fraction      *float64        `json:"fraction"`
	Record        *LogRecord      `json:"record"`
	Log           []LogRecord     `json:"log"`
	Outputs       []sessionOutput `json:"outputs"`
	Request       json.RawMessage `json:"request"`
	Name          string          `json:"name"`
	ElapsedMs     int64           `json:"elapsedMs"`
}

// tail keeps the end of what is written to it.
type tail struct {
	mu  sync.Mutex
	buf []byte
}

func (t *tail) Write(p []byte) (int, error) {
	t.mu.Lock()
	defer t.mu.Unlock()
	t.buf = append(t.buf, p...)
	if len(t.buf) > stderrTail {
		t.buf = append([]byte(nil), t.buf[len(t.buf)-stderrTail:]...)
	}
	return len(p), nil
}

func (t *tail) String() string {
	t.mu.Lock()
	defer t.mu.Unlock()
	return string(t.buf)
}

const apiKeyEnv = "GGEN_API_KEY"

func childEnv(env []string) []string {
	out := []string{}
	for _, e := range os.Environ() {
		name, _, _ := strings.Cut(e, "=")
		if !strings.EqualFold(name, apiKeyEnv) {
			out = append(out, e)
		}
	}
	return append(out, env...)
}

// sessionStart is the process of a session. With graceful, a start that fails, is cancelled or panics
// ends the process's input and waits for it to exit instead of killing it.
type sessionStart struct {
	binary      string
	args, env   []string
	onProvision func(Provision)
	graceful    bool
}

func startSession(ctx context.Context, start sessionStart) (*session, error) {
	binary := start.binary
	cmd := exec.Command(binary, append([]string{"session"}, start.args...)...)
	cmd.Env = childEnv(start.env)
	cmd.WaitDelay = time.Second
	s := &session{
		binary:     binary,
		cmd:        cmd,
		stderr:     &tail{},
		ready:      make(chan error, 1),
		done:       make(chan struct{}),
		provisions: make(chan Provision),
		starting:   make(chan struct{}),
		pending:    map[string]*job{},
		queries:    map[string]chan answer{},
		outWake:    make(chan struct{}, 1),
	}
	cmd.Stderr = s.stderr
	stdin, err := cmd.StdinPipe()
	if err != nil {
		return nil, errorf(CodeProcessExited, "%s: %v", binary, err)
	}
	stdout, err := cmd.StdoutPipe()
	if err != nil {
		return nil, errorf(CodeProcessExited, "%s: %v", binary, err)
	}
	if err := cmd.Start(); err != nil {
		return nil, errorf(CodeProcessExited, "%s: %v", binary, err)
	}
	s.stdin = stdin
	go s.write()
	go s.read(stdout)
	opened, failed := false, false
	defer func() {
		close(s.starting)
		if opened {
			return
		}
		if !failed && !start.graceful {
			_ = cmd.Process.Kill()
		}
		s.close()
	}()
	for {
		select {
		case p := <-s.provisions:
			if start.onProvision != nil {
				start.onProvision(p)
			}
		case err := <-s.ready:
			if err != nil {
				failed = true
				return nil, err
			}
			opened = true
			return s, nil
		case <-ctx.Done():
			return nil, ctx.Err()
		}
	}
}

// started reports the outcome of the start once; later outcomes are dropped.
func (s *session) started(err error) {
	select {
	case s.ready <- err:
	default:
	}
}

func (s *session) pid() int { return s.cmd.Process.Pid }

func (s *session) send(line []byte) {
	s.outMu.Lock()
	if !s.outEnd {
		s.outbox = append(s.outbox, line)
	}
	s.outMu.Unlock()
	s.wake()
}

func (s *session) endInput() {
	s.outMu.Lock()
	s.outEnd = true
	s.outMu.Unlock()
	s.wake()
}

func (s *session) wake() {
	select {
	case s.outWake <- struct{}{}:
	default:
	}
}

func (s *session) write() {
	defer s.stdin.Close()
	for range s.outWake {
		s.outMu.Lock()
		lines, end := s.outbox, s.outEnd
		s.outbox = nil
		s.outMu.Unlock()
		for _, line := range lines {
			if _, err := s.stdin.Write(line); err != nil {
				return
			}
		}
		if end {
			return
		}
	}
}

func (s *session) read(stdout io.Reader) {
	defer s.exited()
	r := bufio.NewReaderSize(stdout, 64<<10)
	ready := false
	for {
		line, err := r.ReadBytes('\n')
		if len(line) > 0 {
			e, err := parseEvent(line)
			if err != nil && !ready {
				s.started(err)
			} else if err != nil {
				s.refuse(e, err)
			} else if e != nil {
				switch {
				case ready:
					s.receive(e)
				case e.Type == "provision":
					select {
					case s.provisions <- Provision{Name: e.Name, Status: e.Status, ElapsedMs: e.ElapsedMs}:
					case <-s.starting:
					}
				case e.Type == "ready":
					ready = true
					if e.Health != nil {
						s.backend = e.Health.Backend
					}
					s.started(nil)
				case e.Type == "error":
					failure := e.Error.err()
					failure.Stderr = s.stderr.String()
					s.started(failure)
				}
			}
		}
		if err != nil {
			return
		}
	}
}

// parseEvent returns nil for a line that is not a JSON object, or is of an unknown type. The event has only its type and ID when
// the rest cannot be read, with the error of what waits for it.
func parseEvent(line []byte) (*event, error) {
	var head struct {
		Type string `json:"type"`
		ID   string `json:"id"`
	}
	if !bytes.HasPrefix(bytes.TrimSpace(line), []byte("{")) || !json.Valid(line) {
		return nil, nil
	}
	if err := json.Unmarshal(line, &head); err != nil {
		return &event{Type: head.Type, ID: head.ID}, errorf(CodeInternal, "an unreadable event: %v", err)
	}
	switch head.Type {
	case "provision", "ready", "health", "status", "log", "succeeded", "failed", "cancelled", "error":
	default:
		return nil, nil
	}
	e := &event{}
	if err := json.Unmarshal(line, e); err != nil {
		return &event{Type: head.Type, ID: head.ID}, errorf(CodeInternal, "an unreadable event: %v", err)
	}
	return e, nil
}

// refuse fails what waits for an event that cannot be read; a job that has not ended is cancelled.
func (s *session) refuse(e *event, failure error) {
	s.mu.Lock()
	q, ok := s.queries[e.ID]
	delete(s.queries, e.ID)
	j := s.pending[e.ID]
	s.mu.Unlock()
	switch {
	case ok:
		q <- answer{err: failure}
	case j == nil:
	default:
		switch e.Type {
		case "succeeded", "failed", "cancelled", "error":
			s.settle(e.ID)
		default:
			s.cancel(j)
		}
		j.finish(jobEnd{err: failure})
	}
}

func (s *session) exited() {
	waitErr := s.cmd.Wait()
	how := ""
	if s.cmd.ProcessState != nil {
		how = " (" + s.cmd.ProcessState.String() + ")"
	} else if waitErr != nil {
		how = " (" + waitErr.Error() + ")"
	}
	failure := &Error{Code: CodeProcessExited, Message: s.binary + " exited" + how, Stderr: s.stderr.String()}
	s.mu.Lock()
	s.exitErr = failure
	jobs, queries, closing := s.pending, s.queries, s.closing
	s.pending, s.queries = map[string]*job{}, map[string]chan answer{}
	s.mu.Unlock()
	s.started(failure)
	s.endInput()
	for _, j := range jobs {
		if closing {
			j.finish(jobEnd{err: errorf(CodeCancelled, "the session was closed")})
		} else {
			j.finish(jobEnd{err: failure})
		}
	}
	for _, q := range queries {
		q <- answer{err: failure}
	}
	close(s.done)
}

func (s *session) receive(e *event) {
	if e.ID == "" {
		return
	}
	if e.Type == "health" || e.Type == "error" {
		s.mu.Lock()
		q, ok := s.queries[e.ID]
		delete(s.queries, e.ID)
		s.mu.Unlock()
		if ok {
			if e.Type == "health" && e.Health == nil {
				q <- answer{err: errorf(CodeInternal, "an unreadable event: health without health")}
			} else if e.Type == "health" {
				q <- answer{health: e.Health}
			} else {
				q <- answer{err: e.Error.err()}
			}
			return
		}
	}
	s.mu.Lock()
	j := s.pending[e.ID]
	s.mu.Unlock()
	if j == nil {
		return
	}
	switch e.Type {
	case "status", "log":
		j.notify(e)
	case "succeeded":
		s.settle(e.ID)
		j.finish(jobEnd{succeeded: e})
	case "failed":
		s.settle(e.ID)
		failure := e.Error.err()
		failure.Log = e.Log
		if failure.Log == nil {
			failure.Log = []LogRecord{}
		}
		j.finish(jobEnd{err: failure})
	case "cancelled":
		s.settle(e.ID)
		j.finish(jobEnd{cancelled: true})
	case "error":
		s.settle(e.ID)
		j.finish(jobEnd{err: e.Error.err()})
	}
}

func (s *session) settle(id string) {
	s.mu.Lock()
	delete(s.pending, id)
	s.mu.Unlock()
}

func (s *session) checkOpen() error {
	if s.exitErr != nil {
		return s.exitErr
	}
	if s.closing {
		return errorf(CodeProcessExited, "the session is closed")
	}
	return nil
}

func (s *session) submit(id string, request json.RawMessage) (*job, error) {
	line, err := json.Marshal(struct {
		Type    string          `json:"type"`
		ID      string          `json:"id"`
		Request json.RawMessage `json:"request"`
	}{"submit", id, request})
	if err != nil {
		return nil, err
	}
	if len(line)+1 > maxLineBytes {
		return nil, errorf(CodePayloadTooLarge, "the request exceeds %d bytes", maxLineBytes)
	}
	j := &job{id: id, wake: make(chan struct{}, 1)}
	s.mu.Lock()
	if err := s.checkOpen(); err != nil {
		s.mu.Unlock()
		return nil, err
	}
	if _, ok := s.pending[id]; ok {
		s.mu.Unlock()
		return nil, errorf(CodeJobConflict, "job %s is already running", id)
	}
	s.pending[id] = j
	s.mu.Unlock()
	s.send(append(line, '\n'))
	return j, nil
}

// cancel asks the process to cancel j, unless j ended; a later job of the same ID is left alone.
func (s *session) cancel(j *job) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.pending[j.id] != j {
		return
	}
	line, _ := json.Marshal(map[string]string{"type": "cancel", "id": j.id})
	s.send(append(line, '\n'))
}

func (s *session) health(ctx context.Context) (*Health, error) {
	id := newID()
	q := make(chan answer, 1)
	s.mu.Lock()
	if err := s.checkOpen(); err != nil {
		s.mu.Unlock()
		return nil, err
	}
	s.queries[id] = q
	s.mu.Unlock()
	line, _ := json.Marshal(map[string]string{"type": "health", "id": id})
	s.send(append(line, '\n'))
	select {
	case a := <-q:
		return a.health, a.err
	case <-ctx.Done():
		s.mu.Lock()
		delete(s.queries, id)
		s.mu.Unlock()
		return nil, ctx.Err()
	}
}

// close ends the input, so the process cancels its jobs and exits, and waits for it.
func (s *session) close() {
	s.mu.Lock()
	s.closing = true
	s.mu.Unlock()
	s.endInput()
	<-s.done
}

// job is a submitted job. Its events wait in a queue for the goroutine that submitted it.
type job struct {
	id   string
	wake chan struct{}

	mu     sync.Mutex
	events []*event
	end    *jobEnd
}

type jobEnd struct {
	succeeded *event
	err       error
	cancelled bool
}

func (j *job) notify(e *event) {
	j.mu.Lock()
	j.events = append(j.events, e)
	j.mu.Unlock()
	j.signal()
}

func (j *job) finish(end jobEnd) {
	j.mu.Lock()
	if j.end == nil {
		j.end = &end
	}
	j.mu.Unlock()
	j.signal()
}

func (j *job) signal() {
	select {
	case j.wake <- struct{}{}:
	default:
	}
}

func (j *job) take() ([]*event, *jobEnd) {
	j.mu.Lock()
	defer j.mu.Unlock()
	events := j.events
	j.events = nil
	return events, j.end
}

func newID() string {
	var b [16]byte
	_, _ = rand.Read(b[:])
	b[6] = b[6]&0x0f | 0x40
	b[8] = b[8]&0x3f | 0x80
	return fmt.Sprintf("%x-%x-%x-%x-%x", b[0:4], b[4:6], b[6:8], b[8:10], b[10:16])
}
