package ggen

import (
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"sync"
	"syscall"
)

// Result is the outputs of a job by name, and the request as run.
type Result struct {
	// Outputs holds an *Image, *Images, *Audio, *Video, *Transcript, *Beats, *Raster, *Intrinsics,
	// *Embedding, *Detections, *Shots, *Tracks, *Poses, *Faces, *Caption, *Classes, *Trajectories or *Cameras by output name.
	Outputs map[string]Output
	// Request is the request as run, with defaults and the seed filled in.
	Request json.RawMessage
}

// Output is an *Image, *Images, *Audio, *Video, *Transcript, *Beats, *Raster, *Intrinsics, *Embedding,
// *Detections, *Shots, *Tracks, *Poses, *Faces, *Caption, *Classes, *Trajectories or *Cameras.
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

// Image is a PNG image.
type Image struct {
	File
	Width  int
	Height int
}

// Audio is a WAV or Ogg Vorbis file.
type Audio struct {
	File
	SampleRate int
	Channels   int
}

// Video is a WebM file of Count frames.
type Video struct {
	File
	Width  int
	Height int
	FPS    float64
	Count  int
	// Audio is the audio track, or nil.
	Audio *AudioTrack
}

// Transcript is a JSON file of a TranscriptContent.
type Transcript struct {
	File
}

// Read reads and parses the file.
func (t *Transcript) Read() (*TranscriptContent, error) {
	data, err := t.Bytes()
	if err != nil {
		return nil, err
	}
	var content TranscriptContent
	if err := json.Unmarshal(data, &content); err != nil {
		return nil, err
	}
	return &content, nil
}

// Beats is a JSON file of a BeatsContent.
type Beats struct {
	File
}

// Read reads and parses the file.
func (b *Beats) Read() (*BeatsContent, error) {
	data, err := b.Bytes()
	if err != nil {
		return nil, err
	}
	var content BeatsContent
	if err := json.Unmarshal(data, &content); err != nil {
		return nil, err
	}
	return &content, nil
}

// Raster is float32 values without a header, Channels per pixel, row by row from the top left; for video,
// frame after frame, with Count and FPS set. DType is "float32", ByteOrder "little" and Layout "hwc".
type Raster struct {
	File
	Width     int
	Height    int
	Channels  int
	DType     string
	ByteOrder string
	Layout    string
	Count     int
	FPS       float64
}

// Intrinsics is a JSON file of an IntrinsicsContent.
type Intrinsics struct {
	File
}

// Read reads and parses the file.
func (i *Intrinsics) Read() (*IntrinsicsContent, error) {
	data, err := i.Bytes()
	if err != nil {
		return nil, err
	}
	var content IntrinsicsContent
	if err := json.Unmarshal(data, &content); err != nil {
		return nil, err
	}
	return &content, nil
}

// Embedding is a JSON file of an EmbeddingContent.
type Embedding struct {
	File
}

// Read reads and parses the file.
func (e *Embedding) Read() (*EmbeddingContent, error) {
	data, err := e.Bytes()
	if err != nil {
		return nil, err
	}
	var content EmbeddingContent
	if err := json.Unmarshal(data, &content); err != nil {
		return nil, err
	}
	return &content, nil
}

// Detections is a JSON file of a DetectionsContent.
type Detections struct {
	File
}

// Read reads and parses the file.
func (d *Detections) Read() (*DetectionsContent, error) {
	data, err := d.Bytes()
	if err != nil {
		return nil, err
	}
	var content DetectionsContent
	if err := json.Unmarshal(data, &content); err != nil {
		return nil, err
	}
	return &content, nil
}

// Shots is a JSON file of a ShotsContent.
type Shots struct {
	File
}

// Read reads and parses the file.
func (s *Shots) Read() (*ShotsContent, error) {
	data, err := s.Bytes()
	if err != nil {
		return nil, err
	}
	var content ShotsContent
	if err := json.Unmarshal(data, &content); err != nil {
		return nil, err
	}
	return &content, nil
}

// Tracks is a JSON file of a TracksContent.
type Tracks struct {
	File
}

// Read reads and parses the file.
func (s *Tracks) Read() (*TracksContent, error) {
	data, err := s.Bytes()
	if err != nil {
		return nil, err
	}
	var content TracksContent
	if err := json.Unmarshal(data, &content); err != nil {
		return nil, err
	}
	return &content, nil
}

// Poses is a JSON file of a PosesContent.
type Poses struct {
	File
}

// Read reads and parses the file.
func (s *Poses) Read() (*PosesContent, error) {
	data, err := s.Bytes()
	if err != nil {
		return nil, err
	}
	var content PosesContent
	if err := json.Unmarshal(data, &content); err != nil {
		return nil, err
	}
	return &content, nil
}

// Faces is a JSON file of a FacesContent.
type Faces struct {
	File
}

// Read reads and parses the file.
func (s *Faces) Read() (*FacesContent, error) {
	data, err := s.Bytes()
	if err != nil {
		return nil, err
	}
	var content FacesContent
	if err := json.Unmarshal(data, &content); err != nil {
		return nil, err
	}
	return &content, nil
}

// Caption is a JSON file of a CaptionContent.
type Caption struct {
	File
}

// Read reads and parses the file.
func (s *Caption) Read() (*CaptionContent, error) {
	data, err := s.Bytes()
	if err != nil {
		return nil, err
	}
	var content CaptionContent
	if err := json.Unmarshal(data, &content); err != nil {
		return nil, err
	}
	return &content, nil
}

// Classes is a JSON file of a ClassesContent.
type Classes struct {
	File
}

// Read reads and parses the file.
func (s *Classes) Read() (*ClassesContent, error) {
	data, err := s.Bytes()
	if err != nil {
		return nil, err
	}
	var content ClassesContent
	if err := json.Unmarshal(data, &content); err != nil {
		return nil, err
	}
	return &content, nil
}

// Trajectories is a JSON file of a TrajectoriesContent.
type Trajectories struct {
	File
}

// Read reads and parses the file.
func (s *Trajectories) Read() (*TrajectoriesContent, error) {
	data, err := s.Bytes()
	if err != nil {
		return nil, err
	}
	var content TrajectoriesContent
	if err := json.Unmarshal(data, &content); err != nil {
		return nil, err
	}
	return &content, nil
}

// Cameras is a JSON file of a CamerasContent.
type Cameras struct {
	File
}

// Read reads and parses the file.
func (s *Cameras) Read() (*CamerasContent, error) {
	data, err := s.Bytes()
	if err != nil {
		return nil, err
	}
	var content CamerasContent
	if err := json.Unmarshal(data, &content); err != nil {
		return nil, err
	}
	return &content, nil
}

// AudioTrack is the audio track of a Video.
type AudioTrack struct {
	SampleRate int `json:"sampleRate"`
	Channels   int `json:"channels"`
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

func (*Image) output()        {}
func (*Audio) output()        {}
func (*Video) output()        {}
func (*Images) output()       {}
func (*Transcript) output()   {}
func (*Beats) output()        {}
func (*Raster) output()       {}
func (*Intrinsics) output()   {}
func (*Embedding) output()    {}
func (*Detections) output()   {}
func (*Shots) output()        {}
func (*Tracks) output()       {}
func (*Poses) output()        {}
func (*Faces) output()        {}
func (*Caption) output()      {}
func (*Classes) output()      {}
func (*Trajectories) output() {}
func (*Cameras) output()      {}

type sessionOutput struct {
	Name       string      `json:"name"`
	Type       string      `json:"type"`
	MediaType  string      `json:"mediaType"`
	Size       int64       `json:"size"`
	SHA256     string      `json:"sha256"`
	File       string      `json:"file"`
	Width      int         `json:"width"`
	Height     int         `json:"height"`
	SampleRate int         `json:"sampleRate"`
	Channels   int         `json:"channels"`
	FPS        float64     `json:"fps"`
	Count      int         `json:"count"`
	DType      string      `json:"dtype"`
	ByteOrder  string      `json:"byteOrder"`
	Layout     string      `json:"layout"`
	Audio      *AudioTrack `json:"audio"`
	Items      []struct {
		Size   int64  `json:"size"`
		SHA256 string `json:"sha256"`
		File   string `json:"file"`
	} `json:"items"`
}

func (o *sessionOutput) toOutput(m *moves) (Output, error) {
	file := File{Name: o.Name, MediaType: o.MediaType, Size: o.Size, SHA256: o.SHA256, origin: o.File, moves: m}
	switch o.Type {
	case "image":
		return &Image{File: file, Width: o.Width, Height: o.Height}, nil
	case "audio":
		return &Audio{File: file, SampleRate: o.SampleRate, Channels: o.Channels}, nil
	case "video":
		return &Video{File: file, Width: o.Width, Height: o.Height, FPS: o.FPS, Count: o.Count, Audio: o.Audio}, nil
	case "transcript":
		return &Transcript{File: file}, nil
	case "beats":
		return &Beats{File: file}, nil
	case "raster":
		return &Raster{
			File: file, Width: o.Width, Height: o.Height, Channels: o.Channels, DType: o.DType,
			ByteOrder: o.ByteOrder, Layout: o.Layout, Count: o.Count, FPS: o.FPS,
		}, nil
	case "intrinsics":
		return &Intrinsics{File: file}, nil
	case "embedding":
		return &Embedding{File: file}, nil
	case "detections":
		return &Detections{File: file}, nil
	case "shots":
		return &Shots{File: file}, nil
	case "tracks":
		return &Tracks{File: file}, nil
	case "poses":
		return &Poses{File: file}, nil
	case "faces":
		return &Faces{File: file}, nil
	case "caption":
		return &Caption{File: file}, nil
	case "classes":
		return &Classes{File: file}, nil
	case "trajectories":
		return &Trajectories{File: file}, nil
	case "cameras":
		return &Cameras{File: file}, nil
	case "images":
		images := &Images{Name: o.Name, MediaType: o.MediaType, Count: o.Count, Width: o.Width, Height: o.Height, FPS: o.FPS}
		for i, item := range o.Items {
			images.Items = append(images.Items, &Image{
				Name: fmt.Sprintf("%s/%d", o.Name, i), MediaType: o.MediaType, Size: item.Size,
				SHA256: item.SHA256, origin: item.File, moves: m,
				Width:  o.Width,
				Height: o.Height,
			})
		}
		return images, nil
	}
	return nil, fmt.Errorf("ggen: output %s of unknown type %q", o.Name, o.Type)
}
