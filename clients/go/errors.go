package ggen

import "fmt"

// Code is the kind of an Error: one of the server's error codes, CodeBinaryUnavailable or CodeProcessExited.
type Code string

const (
	// CodeBinaryUnavailable is a binary that could not be downloaded or verified, or is missing with download off.
	CodeBinaryUnavailable Code = "BINARY_UNAVAILABLE"
	// CodeProcessExited is a ggen process that failed to start or exited.
	CodeProcessExited Code = "PROCESS_EXITED"
)

// LogRecord is one line of a job log.
type LogRecord struct {
	Level   string `json:"level"`
	Message string `json:"message"`
}

// Error is every failure of this package but a cancellation by a context.
type Error struct {
	Code    Code
	Message string
	// Field is the request field that caused the error, such as "params.steps".
	Field string
	// Log is the log of a failed job.
	Log []LogRecord
	// Stderr is the end of the process's stderr, for CodeProcessExited and a failed `ggen bundle`.
	Stderr string
	// exited is a process that ran and exited with a failure.
	exited bool
}

func (e *Error) Error() string {
	return fmt.Sprintf("ggen: %s: %s", e.Code, e.Message)
}

type errorDetail struct {
	Code    Code   `json:"code"`
	Message string `json:"message"`
	Field   string `json:"field"`
}

func (d *errorDetail) err() *Error {
	if d == nil {
		return errorf(CodeInternal, "an error event without an error")
	}
	return &Error{Code: d.Code, Message: d.Message, Field: d.Field}
}

func errorf(code Code, format string, args ...any) *Error {
	return &Error{Code: code, Message: fmt.Sprintf(format, args...)}
}
