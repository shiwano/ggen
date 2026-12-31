package ggen

import (
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"slices"
	"sync"
	"syscall"
)

// Result is the outputs of a job by name, and the request as run.
type Result struct {
	// Outputs holds each Output by name.
	Outputs map[string]Output
	// Request is the request as run, with defaults and the seed filled in.
	Request json.RawMessage
}

// Output is a pointer to one of the output types: an *Image, *Images, *Audio, *Video or *Raster, or a
// type with a Read method, such as *Transcript.
type Output interface {
	output()
}

// moves records where Save moved each session file, and the file's identity there, so a resubmitted
// job's outputs point to it.
type moves struct {
	mu    sync.Mutex
	moved map[string]moved
}

type moved struct {
	path string
	info os.FileInfo
}

func (m *moves) get(origin string) (moved, bool) {
	m.mu.Lock()
	defer m.mu.Unlock()
	v, ok := m.moved[origin]
	return v, ok
}

func (m *moves) set(origin string, v moved) {
	m.mu.Lock()
	defer m.mu.Unlock()
	if m.moved == nil {
		m.moved = map[string]moved{}
	}
	m.moved[origin] = v
}

// File is an output file. It is removed after WithOutputTTL or at Close unless saved.
type File struct {
	Name      string
	MediaType string
	Size      int64
	SHA256    string
	origin    string
	moves     *moves
}

func (f *File) file() *File { return f }

// Path returns the absolute path of the file. It fails once another file was saved over it.
func (f *File) Path() (string, error) {
	m, ok := f.moves.get(f.origin)
	if !ok {
		return f.origin, nil
	}
	if now, err := os.Stat(m.path); err == nil && !os.SameFile(now, m.info) {
		return "", fmt.Errorf("ggen: %s no longer holds %s; it was overwritten", m.path, f.Name)
	}
	return m.path, nil
}

// Bytes reads the file.
func (f *File) Bytes() ([]byte, error) {
	path, err := f.Path()
	if err != nil {
		return nil, err
	}
	return os.ReadFile(path)
}

// Open opens the file for reading.
func (f *File) Open() (*os.File, error) {
	path, err := f.Path()
	if err != nil {
		return nil, err
	}
	return os.Open(path)
}

// Save moves the file to path, copying it across file systems. Path returns path afterwards, also in
// the result of a resubmitted job.
func (f *File) Save(path string) error {
	target, err := filepath.Abs(path)
	if err != nil {
		return err
	}
	if err := os.MkdirAll(filepath.Dir(target), 0o755); err != nil {
		return err
	}
	source, err := f.Path()
	if err != nil {
		return err
	}
	info, err := identity(source)
	if err != nil {
		return err
	}
	if err := os.Rename(source, target); err != nil {
		if !crossDevice(err) {
			return err
		}
		if info, err = copyFile(source, target); err != nil {
			return err
		}
		_ = os.Remove(source)
	}
	f.moves.set(f.origin, moved{path: target, info: info})
	return nil
}

// identity is the FileInfo of path read through an open handle, so that os.SameFile can compare it
// after path is gone; os.Stat on Windows reads the file ID from the path only when compared.
func identity(path string) (os.FileInfo, error) {
	f, err := os.Open(path)
	if err != nil {
		return nil, err
	}
	defer f.Close()
	return f.Stat()
}

// crossDevice is a rename that failed for moving across file systems; Windows reports
// ERROR_NOT_SAME_DEVICE (17) for it.
func crossDevice(err error) bool {
	var errno syscall.Errno
	return errors.As(err, &errno) && (errno == syscall.EXDEV || isWindows() && errno == 17)
}

// copyFile copies source to target through a temporary file and returns the identity of the copy.
func copyFile(source, target string) (_ os.FileInfo, err error) {
	in, err := os.Open(source)
	if err != nil {
		return nil, err
	}
	defer in.Close()
	temp, err := os.CreateTemp(filepath.Dir(target), filepath.Base(target)+".*.tmp")
	if err != nil {
		return nil, err
	}
	defer func() {
		if err != nil {
			_ = os.Remove(temp.Name())
		}
	}()
	if _, err := io.Copy(temp, in); err != nil {
		temp.Close()
		return nil, err
	}
	info, err := temp.Stat()
	if closeErr := temp.Close(); err == nil {
		err = closeErr
	}
	if err != nil {
		return nil, err
	}
	return info, os.Rename(temp.Name(), target)
}

// JSONFile is an output file of JSON that holds a T.
type JSONFile[T any] struct{ File }

// Read reads and parses the file.
func (f *JSONFile[T]) Read() (*T, error) {
	data, err := f.Bytes()
	if err != nil {
		return nil, err
	}
	content := new(T)
	if err := json.Unmarshal(data, content); err != nil {
		return nil, err
	}
	return content, nil
}

// Images is a sequence of images, such as the frames of a video, each an *Image in Items.
type Images struct {
	Name      string
	MediaType string
	Count     int
	Width     int
	Height    int
	// FPS is set for the frames of a video.
	FPS   float64
	Items []*Image
}

// sessionOutput is an output in a succeeded event. decoded is nil for one of an unknown type.
type sessionOutput struct {
	Name  string `json:"name"`
	Type  string `json:"type"`
	File  string `json:"file"`
	Items []struct {
		File string `json:"file"`
	} `json:"items"`
	decoded Output
}

// UnmarshalJSON relies on encoding/json matching the metadata's keys to the fields of the output
// types regardless of case: tags there would change how a caller's json.Marshal writes them.
func (o *sessionOutput) UnmarshalJSON(data []byte) error {
	type plain sessionOutput
	if err := json.Unmarshal(data, (*plain)(o)); err != nil {
		return err
	}
	if o.decoded = newOutput(o.Type); o.decoded == nil {
		return nil
	}
	if err := json.Unmarshal(data, o.decoded); err != nil {
		return err
	}
	if images, ok := o.decoded.(*Images); ok && slices.Contains(images.Items, nil) {
		return fmt.Errorf("ggen: output %s has a null item", o.Name)
	}
	return nil
}

func (o *sessionOutput) toOutput(m *moves) (Output, error) {
	switch output := o.decoded.(type) {
	case *Images:
		for i, item := range output.Items {
			item.Name, item.MediaType = fmt.Sprintf("%s/%d", o.Name, i), output.MediaType
			item.Width, item.Height = output.Width, output.Height
			item.origin, item.moves = o.Items[i].File, m
		}
	case interface{ file() *File }:
		file := output.file()
		file.origin, file.moves = o.File, m
	default:
		return nil, fmt.Errorf("ggen: output %s of unknown type %q", o.Name, o.Type)
	}
	return o.decoded, nil
}
