package ggen

import (
	"bufio"
	"context"
	"encoding/json"
	"io"
	"os/exec"
	"strconv"
	"strings"
	"sync/atomic"
	"time"
)

// Server is a `ggen serve` process. It lives until Close or its exit.
type Server struct {
	binary  string
	cmd     *exec.Cmd
	stdin   io.WriteCloser
	backend string
	host    string
	port    int
	stderr  *tail
	done    chan struct{}
	closing atomic.Bool
	// exit is how the process exited; err is what Wait returns.
	exit *Error
	err  error
}

// Serve downloads the binary unless it is there and starts `ggen serve` with the options of a local
// Open, WithHost, WithPort and WithAPIKey. It returns once the server listens. Cancelling ctx stops
// the start.
func Serve(ctx context.Context, opts ...Option) (*Server, error) {
	o := newOptions(opts)
	if opened := o.marked("url", "runpod", "onProvision", "outputTtl"); len(opened) > 0 {
		return nil, &Error{Code: CodeInputInvalid, Message: strings.Join(opened, ", ") + ": only with Open", Field: opened[0]}
	}
	if err := o.checkAPIKey(); err != nil {
		return nil, err
	}
	res, err := resolveBinary(ctx, o.binary(), o.backend)
	if err != nil {
		return nil, err
	}
	args, env := o.localArgs(res.backend)
	if len(o.marked("host")) > 0 {
		args = append(args, "--host", o.host)
	}
	if len(o.marked("port")) > 0 {
		args = append(args, "--port", strconv.Itoa(o.port))
	}
	if o.apiKey != nil {
		env = append(env, apiKeyEnv+"="+*o.apiKey)
	}
	return startServer(ctx, res.path, res.backend, args, env)
}

func startServer(ctx context.Context, binary, backend string, args, env []string) (*Server, error) {
	cmd := exec.Command(binary, append(append([]string{"serve"}, args...), "--exit-on-stdin-eof")...)
	cmd.Env = childEnv(env)
	cmd.WaitDelay = time.Second
	s := &Server{binary: binary, cmd: cmd, backend: backend, stderr: &tail{}, done: make(chan struct{})}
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
	first := make(chan []byte, 1)
	go func() {
		r := bufio.NewReader(stdout)
		line, err := r.ReadBytes('\n')
		if err != nil {
			line = nil
		}
		first <- line
		_, _ = io.Copy(io.Discard, r)
		s.exited()
	}()
	select {
	case line := <-first:
		if line == nil {
			<-s.done
			return nil, s.exit
		}
		var listening struct {
			Event string  `json:"event"`
			Host  *string `json:"host"`
			Port  *int    `json:"port"`
		}
		if json.Unmarshal(line, &listening) != nil || listening.Event != "listening" || listening.Host == nil || listening.Port == nil {
			_ = cmd.Process.Kill()
			<-s.done
			return nil, errorf(CodeProcessExited, "%s: unexpected output: %s", binary, trimNewline(line))
		}
		s.host, s.port = *listening.Host, *listening.Port
		return s, nil
	case <-ctx.Done():
		_ = cmd.Process.Kill()
		<-s.done
		return nil, ctx.Err()
	}
}

func (s *Server) exited() {
	waitErr := s.cmd.Wait()
	how := ""
	if s.cmd.ProcessState != nil {
		how = " (" + s.cmd.ProcessState.String() + ")"
	} else if waitErr != nil {
		how = " (" + waitErr.Error() + ")"
	}
	s.exit = &Error{Code: CodeProcessExited, Message: s.binary + " exited" + how, Stderr: s.stderr.String()}
	if !s.closing.Load() && (s.cmd.ProcessState == nil || !s.cmd.ProcessState.Success()) {
		s.err = s.exit
	}
	close(s.done)
}

func trimNewline(line []byte) []byte {
	for len(line) > 0 && (line[len(line)-1] == '\n' || line[len(line)-1] == '\r') {
		line = line[:len(line)-1]
	}
	return line
}

// Backend is the backend the server runs.
func (s *Server) Backend() string { return s.backend }

// Host is the address the server listens on.
func (s *Server) Host() string { return s.host }

// Port is the port the server listens on.
func (s *Server) Port() int { return s.port }

// URL is the URL to pass to WithURL: the loopback address when the server listens on every address.
func (s *Server) URL() string {
	host := s.host
	switch host {
	case "0.0.0.0":
		host = "127.0.0.1"
	case "::":
		host = "[::1]"
	default:
		if strings.Contains(host, ":") {
			host = "[" + host + "]"
		}
	}
	return "http://" + host + ":" + strconv.Itoa(s.port)
}

// PID is the process ID of `ggen serve`.
func (s *Server) PID() int { return s.cmd.Process.Pid }

// Done is closed when the process exits.
func (s *Server) Done() <-chan struct{} { return s.done }

// Wait waits for the process to exit. It returns nil after Close or a clean exit, an Error of
// CodeProcessExited otherwise.
func (s *Server) Wait() error {
	<-s.done
	return s.err
}

// Close cancels unfinished jobs and waits for the process to exit. It returns what Wait returns.
func (s *Server) Close() error {
	s.closing.Store(true)
	_ = s.stdin.Close()
	return s.Wait()
}
