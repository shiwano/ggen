package ggen

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"reflect"
	"slices"
	"testing"
)

type conformanceCase struct {
	Name       string                        `json:"name"`
	Kind       string                        `json:"kind"`
	Fetch      string                        `json:"fetch"`
	Verify     bool                          `json:"verify"`
	Components map[string]ComponentWithLoras `json:"components"`
	Inputs     map[string]any                `json:"inputs"`
	Params     map[string]any                `json:"params"`
	Formats    map[string]any                `json:"formats"`
	Cancel     string                        `json:"cancel"`
	ID         *string                       `json:"id"`
	Cwd        string                        `json:"cwd"`
	Expect     struct {
		Outputs      map[string]map[string]any `json:"outputs"`
		Transcript   map[string]any            `json:"transcript"`
		Beats        map[string]any            `json:"beats"`
		Intrinsics   map[string]any            `json:"intrinsics"`
		Embedding    map[string]any            `json:"embedding"`
		Detections   map[string]any            `json:"detections"`
		Shots        map[string]any            `json:"shots"`
		Tracks       map[string]any            `json:"tracks"`
		Poses        map[string]any            `json:"poses"`
		Faces        map[string]any            `json:"faces"`
		Caption      map[string]any            `json:"caption"`
		Classes      map[string]any            `json:"classes"`
		Trajectories map[string]any            `json:"trajectories"`
		Cameras      map[string]any            `json:"cameras"`
		Request      map[string]any            `json:"request"`
		Progress     map[string]any            `json:"progress"`
		Error        *struct {
			Code    Code    `json:"code"`
			Field   *string `json:"field"`
			Message *string `json:"message"`
			Log     bool    `json:"log"`
		} `json:"error"`
		Cancelled bool `json:"cancelled"`
	} `json:"expect"`
}

func TestConformance(t *testing.T) {
	data, err := os.ReadFile(filepath.Join(root, "tests", "conformance", "cases.json"))
	if err != nil {
		t.Fatal(err)
	}
	var file struct {
		Cases []conformanceCase `json:"cases"`
	}
	if err := json.Unmarshal(data, &file); err != nil {
		t.Fatal(err)
	}
	g := openFake(t)
	for _, c := range file.Cases {
		t.Run(c.Name, func(t *testing.T) {
			if c.Cwd == "" {
				t.Parallel()
			} else {
				t.Chdir(filepath.Join(root, "tests", "conformance", c.Cwd))
			}
			runCase(t, g, c)
		})
	}
}

func resolveMedia(value any) any {
	switch v := value.(type) {
	case []any:
		out := make([]any, len(v))
		for i, item := range v {
			out[i] = resolveMedia(item)
		}
		return out
	case map[string]any:
		if name, ok := v["$media"].(string); ok {
			return filepath.Join(mediaDir, name)
		}
		if path, ok := v["$relative"].(string); ok {
			return path
		}
		if depth, ok := v["$nested"].(float64); ok {
			nested := []any{}
			for range int(depth) - 1 {
				nested = []any{nested}
			}
			return nested
		}
		out := map[string]any{}
		for key, item := range v {
			out[key] = resolveMedia(item)
		}
		return out
	}
	return value
}

func runCase(t *testing.T, g *GGen, c conformanceCase) {
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	var progress []Progress
	var logged []LogRecord
	opts := []JobOption{
		WithProgress(func(p Progress) {
			progress = append(progress, p)
			if c.Cancel == "onProgress" && p.Fraction != nil {
				cancel()
			}
		}),
		WithLog(func(r LogRecord) { logged = append(logged, r) }),
	}
	if c.ID != nil {
		opts = append(opts, WithJobID(*c.ID))
	}
	var result *Result
	var err error
	if c.Fetch != "" {
		err = g.Fetch(ctx, FetchRequest{Kind: c.Fetch, Components: c.Components, Verify: c.Verify}, opts...)
	} else {
		inputs := resolveMedia(c.Inputs).(map[string]any)
		result, err = g.Run(ctx, Raw{Kind: c.Kind, Inputs: inputs, Params: c.Params, Formats: c.Formats}, opts...)
	}
	expect := c.Expect
	if expect.Cancelled {
		if !errors.Is(err, context.Canceled) {
			t.Fatalf("want a cancellation, got %v", err)
		}
		return
	}
	if expect.Error != nil {
		e := asError(t, err)
		if e.Code != expect.Error.Code {
			t.Fatalf("code: want %s, got %s (%s)", expect.Error.Code, e.Code, e.Message)
		}
		if expect.Error.Field != nil && e.Field != *expect.Error.Field {
			t.Errorf("field: want %s, got %s", *expect.Error.Field, e.Field)
		}
		if expect.Error.Message != nil && e.Message != *expect.Error.Message {
			t.Errorf("message: want %s, got %s", *expect.Error.Message, e.Message)
		}
		if expect.Error.Log {
			if len(e.Log) == 0 {
				t.Error("log: empty")
			}
			if !reflect.DeepEqual(e.Log, logged) {
				t.Errorf("log: %v, notified %v", e.Log, logged)
			}
		}
		return
	}
	if err != nil {
		t.Fatal(err)
	}
	if c.Fetch != "" {
		return
	}
	if expect.Outputs != nil {
		var want, got []string
		for name := range expect.Outputs {
			want = append(want, name)
		}
		for name := range result.Outputs {
			got = append(got, name)
		}
		slices.Sort(want)
		slices.Sort(got)
		if !slices.Equal(want, got) {
			t.Fatalf("outputs: want %v, got %v", want, got)
		}
		for name, metadata := range expect.Outputs {
			output := result.Outputs[name]
			view := outputView(output)
			contains(t, name, view, normalize(metadata))
			for _, f := range outputFiles(output) {
				checkFile(t, f)
			}
		}
	}
	if expect.Transcript != nil {
		output, ok := result.Outputs["transcript"].(*Transcript)
		if !ok {
			t.Fatalf("transcript: got %T", result.Outputs["transcript"])
		}
		content, err := output.Read()
		if err != nil {
			t.Fatal(err)
		}
		contains(t, "transcript", normalize(content), normalize(expect.Transcript))
	}
	if expect.Beats != nil {
		output, ok := result.Outputs["beats"].(*Beats)
		if !ok {
			t.Fatalf("beats: got %T", result.Outputs["beats"])
		}
		content, err := output.Read()
		if err != nil {
			t.Fatal(err)
		}
		contains(t, "beats", normalize(content), normalize(expect.Beats))
	}
	if expect.Intrinsics != nil {
		output, ok := result.Outputs["intrinsics"].(*Intrinsics)
		if !ok {
			t.Fatalf("intrinsics: got %T", result.Outputs["intrinsics"])
		}
		content, err := output.Read()
		if err != nil {
			t.Fatal(err)
		}
		contains(t, "intrinsics", normalize(content), normalize(expect.Intrinsics))
	}
	if expect.Embedding != nil {
		output, ok := result.Outputs["embedding"].(*Embedding)
		if !ok {
			t.Fatalf("embedding: got %T", result.Outputs["embedding"])
		}
		content, err := output.Read()
		if err != nil {
			t.Fatal(err)
		}
		contains(t, "embedding", normalize(content), normalize(expect.Embedding))
	}
	if expect.Detections != nil {
		output, ok := result.Outputs["detections"].(*Detections)
		if !ok {
			t.Fatalf("detections: got %T", result.Outputs["detections"])
		}
		content, err := output.Read()
		if err != nil {
			t.Fatal(err)
		}
		contains(t, "detections", normalize(content), normalize(expect.Detections))
	}
	if expect.Shots != nil {
		output, ok := result.Outputs["shots"].(*Shots)
		if !ok {
			t.Fatalf("shots: got %T", result.Outputs["shots"])
		}
		content, err := output.Read()
		if err != nil {
			t.Fatal(err)
		}
		contains(t, "shots", normalize(content), normalize(expect.Shots))
	}
	if expect.Tracks != nil {
		output, ok := result.Outputs["tracks"].(*Tracks)
		if !ok {
			t.Fatalf("tracks: got %T", result.Outputs["tracks"])
		}
		content, err := output.Read()
		if err != nil {
			t.Fatal(err)
		}
		contains(t, "tracks", normalize(content), normalize(expect.Tracks))
	}
	if expect.Poses != nil {
		output, ok := result.Outputs["poses"].(*Poses)
		if !ok {
			t.Fatalf("poses: got %T", result.Outputs["poses"])
		}
		content, err := output.Read()
		if err != nil {
			t.Fatal(err)
		}
		contains(t, "poses", normalize(content), normalize(expect.Poses))
	}
	if expect.Faces != nil {
		output, ok := result.Outputs["faces"].(*Faces)
		if !ok {
			t.Fatalf("faces: got %T", result.Outputs["faces"])
		}
		content, err := output.Read()
		if err != nil {
			t.Fatal(err)
		}
		contains(t, "faces", normalize(content), normalize(expect.Faces))
	}
	if expect.Caption != nil {
		output, ok := result.Outputs["caption"].(*Caption)
		if !ok {
			t.Fatalf("caption: got %T", result.Outputs["caption"])
		}
		content, err := output.Read()
		if err != nil {
			t.Fatal(err)
		}
		contains(t, "caption", normalize(content), normalize(expect.Caption))
	}
	if expect.Classes != nil {
		output, ok := result.Outputs["classes"].(*Classes)
		if !ok {
			t.Fatalf("classes: got %T", result.Outputs["classes"])
		}
		content, err := output.Read()
		if err != nil {
			t.Fatal(err)
		}
		contains(t, "classes", normalize(content), normalize(expect.Classes))
	}
	if expect.Trajectories != nil {
		output, ok := result.Outputs["trajectories"].(*Trajectories)
		if !ok {
			t.Fatalf("trajectories: got %T", result.Outputs["trajectories"])
		}
		content, err := output.Read()
		if err != nil {
			t.Fatal(err)
		}
		contains(t, "trajectories", normalize(content), normalize(expect.Trajectories))
	}
	if expect.Cameras != nil {
		output, ok := result.Outputs["cameras"].(*Cameras)
		if !ok {
			t.Fatalf("cameras: got %T", result.Outputs["cameras"])
		}
		content, err := output.Read()
		if err != nil {
			t.Fatal(err)
		}
		contains(t, "cameras", normalize(content), normalize(expect.Cameras))
	}
	if expect.Request != nil {
		var request any
		if err := json.Unmarshal(result.Request, &request); err != nil {
			t.Fatal(err)
		}
		contains(t, "request", request, normalize(expect.Request))
	}
	if expect.Progress != nil {
		want := normalize(expect.Progress)
		matched := slices.ContainsFunc(progress, func(p Progress) bool {
			view := normalize(map[string]any{
				"status": p.Status, "queuePosition": p.QueuePosition, "fraction": p.Fraction,
			})
			return len(mismatches("progress", view, want)) == 0
		})
		if !matched {
			t.Errorf("no progress matches %v in %v", want, progress)
		}
	}
}

func normalize(v any) any {
	data, err := json.Marshal(v)
	if err != nil {
		panic(err)
	}
	var out any
	if err := json.Unmarshal(data, &out); err != nil {
		panic(err)
	}
	return out
}

func outputView(o Output) any {
	var view map[string]any
	switch o := o.(type) {
	case *Image:
		view = map[string]any{"type": "image", "mediaType": o.MediaType, "width": o.Width, "height": o.Height}
	case *Audio:
		view = map[string]any{"type": "audio", "mediaType": o.MediaType, "sampleRate": o.SampleRate, "channels": o.Channels}
	case *Video:
		view = map[string]any{
			"type": "video", "mediaType": o.MediaType, "width": o.Width, "height": o.Height,
			"fps": o.FPS, "count": o.Count, "audio": o.Audio,
		}
	case *Transcript:
		view = map[string]any{"type": "transcript", "mediaType": o.MediaType}
	case *Beats:
		view = map[string]any{"type": "beats", "mediaType": o.MediaType}
	case *Raster:
		view = map[string]any{
			"type": "raster", "mediaType": o.MediaType, "width": o.Width, "height": o.Height,
			"channels": o.Channels, "dtype": o.DType, "byteOrder": o.ByteOrder, "layout": o.Layout,
			"count": o.Count, "fps": o.FPS,
		}
	case *Intrinsics:
		view = map[string]any{"type": "intrinsics", "mediaType": o.MediaType}
	case *Embedding:
		view = map[string]any{"type": "embedding", "mediaType": o.MediaType}
	case *Detections:
		view = map[string]any{"type": "detections", "mediaType": o.MediaType}
	case *Shots:
		view = map[string]any{"type": "shots", "mediaType": o.MediaType}
	case *Tracks:
		view = map[string]any{"type": "tracks", "mediaType": o.MediaType}
	case *Poses:
		view = map[string]any{"type": "poses", "mediaType": o.MediaType}
	case *Faces:
		view = map[string]any{"type": "faces", "mediaType": o.MediaType}
	case *Caption:
		view = map[string]any{"type": "caption", "mediaType": o.MediaType}
	case *Classes:
		view = map[string]any{"type": "classes", "mediaType": o.MediaType}
	case *Trajectories:
		view = map[string]any{"type": "trajectories", "mediaType": o.MediaType}
	case *Cameras:
		view = map[string]any{"type": "cameras", "mediaType": o.MediaType}
	case *Images:
		view = map[string]any{
			"type": "images", "mediaType": o.MediaType, "count": o.Count, "width": o.Width,
			"height": o.Height, "fps": o.FPS,
		}
	}
	return normalize(view)
}

func outputFiles(o Output) []*File {
	switch o := o.(type) {
	case *Image:
		return []*File{&o.File}
	case *Audio:
		return []*File{&o.File}
	case *Video:
		return []*File{&o.File}
	case *Transcript:
		return []*File{&o.File}
	case *Beats:
		return []*File{&o.File}
	case *Raster:
		return []*File{&o.File}
	case *Intrinsics:
		return []*File{&o.File}
	case *Embedding:
		return []*File{&o.File}
	case *Detections:
		return []*File{&o.File}
	case *Shots:
		return []*File{&o.File}
	case *Tracks:
		return []*File{&o.File}
	case *Poses:
		return []*File{&o.File}
	case *Faces:
		return []*File{&o.File}
	case *Caption:
		return []*File{&o.File}
	case *Classes:
		return []*File{&o.File}
	case *Trajectories:
		return []*File{&o.File}
	case *Cameras:
		return []*File{&o.File}
	case *Images:
		files := make([]*File, len(o.Items))
		for i, item := range o.Items {
			files[i] = &item.File
		}
		return files
	}
	return nil
}

func checkFile(t *testing.T, f *File) {
	t.Helper()
	data, err := f.Bytes()
	if err != nil {
		t.Fatal(err)
	}
	if int64(len(data)) != f.Size {
		t.Errorf("%s: size %d, want %d", f.Name, len(data), f.Size)
	}
	sum := sha256.Sum256(data)
	if hex.EncodeToString(sum[:]) != f.SHA256 {
		t.Errorf("%s: sha256 mismatch", f.Name)
	}
}

// contains checks that actual holds the expected values; {"$type": "integer"} matches any integer and
// {"$suffix": [...]} an array that ends with those items.
func contains(t *testing.T, path string, actual, expected any) {
	t.Helper()
	for _, m := range mismatches(path, actual, expected) {
		t.Error(m)
	}
}

func mismatches(path string, actual, expected any) []string {
	if want, ok := expected.(map[string]any); ok {
		if want["$type"] == "integer" {
			n, ok := actual.(float64)
			if !ok || n != float64(int64(n)) {
				return []string{fmt.Sprintf("%s: want an integer, got %v", path, actual)}
			}
			return nil
		}
		if want["$type"] == "number" {
			if _, ok := actual.(float64); !ok {
				return []string{fmt.Sprintf("%s: want a number, got %v", path, actual)}
			}
			return nil
		}
		if suffix, ok := want["$suffix"].([]any); ok {
			got, ok := actual.([]any)
			if !ok || len(got) < len(suffix) || !reflect.DeepEqual(got[len(got)-len(suffix):], suffix) {
				return []string{fmt.Sprintf("%s: want a suffix %v, got %v", path, suffix, actual)}
			}
			return nil
		}
		got, ok := actual.(map[string]any)
		if !ok {
			return []string{fmt.Sprintf("%s: want an object, got %v", path, actual)}
		}
		var out []string
		for key, value := range want {
			out = append(out, mismatches(path+"."+key, got[key], value)...)
		}
		return out
	}
	if !reflect.DeepEqual(actual, expected) {
		return []string{fmt.Sprintf("%s: want %v, got %v", path, expected, actual)}
	}
	return nil
}
