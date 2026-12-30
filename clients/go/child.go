package ggen

import (
	"bytes"
	"context"
	"errors"
	"io"
	"os"
	"os/exec"
	"strings"
	"sync"
	"time"
)

const stderrTail = 16 * 1024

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

// child is a `ggen` process that lives until its stdin ends.
type child struct {
	binary string
	cmd    *exec.Cmd
	stdin  io.WriteCloser
	stdout io.Reader
	stderr *tail
}

func startChild(binary string, args, env []string) (*child, error) {
	c := &child{binary: binary, cmd: exec.Command(binary, args...), stderr: &tail{}}
	c.cmd.Env = childEnv(env)
	c.cmd.WaitDelay = time.Second
	c.cmd.Stderr = c.stderr
	var err error
	if c.stdin, err = c.cmd.StdinPipe(); err == nil {
		if c.stdout, err = c.cmd.StdoutPipe(); err == nil {
			err = c.cmd.Start()
		}
	}
	if err != nil {
		return nil, errorf(CodeProcessExited, "%s: %v", binary, err)
	}
	return c, nil
}

func (c *child) pid() int { return c.cmd.Process.Pid }

func (c *child) kill() { _ = c.cmd.Process.Kill() }

// wait returns how the process exited, and whether it succeeded. Call it once, after stdout ended.
func (c *child) wait() (*Error, bool) {
	err := c.cmd.Wait()
	how := ""
	if c.cmd.ProcessState != nil {
		how = " (" + c.cmd.ProcessState.String() + ")"
	} else if err != nil {
		how = " (" + err.Error() + ")"
	}
	exit := &Error{Code: CodeProcessExited, Message: c.binary + " exited" + how, Stderr: c.stderr.String()}
	return exit, c.cmd.ProcessState != nil && c.cmd.ProcessState.Success()
}

// runCommand runs binary with env, the caller's environment when nil. A failure returns stdout too.
func runCommand(ctx context.Context, binary string, args, env []string) ([]byte, error) {
	command := strings.Join(append([]string{binary}, args...), " ")
	cmd := exec.CommandContext(ctx, binary, args...)
	cmd.Env = env
	var stdout bytes.Buffer
	stderr := &tail{}
	cmd.Stdout = &stdout
	cmd.Stderr = stderr
	if err := cmd.Run(); err != nil {
		var exit *exec.ExitError
		if !errors.As(err, &exit) {
			return nil, errorf(CodeProcessExited, "%s: %v", command, err)
		}
		e := errorf(CodeProcessExited, "%s exited with %d", command, exit.ExitCode())
		e.Stderr = stderr.String()
		e.exited = true
		return stdout.Bytes(), e
	}
	return stdout.Bytes(), nil
}
