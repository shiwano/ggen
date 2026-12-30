package ggen

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"slices"
	"strings"
	"testing"
)

type conformanceCase struct {
	Name       string                        `json:"name"`
	Kind       string                        `json:"kind"`
	Fetch      string                        `json:"fetch"`
	Verify     bool                          `json:"verify"`
	Components map[string]ComponentWithLoras `json:"components"`
	Inputs     map[string]any                `json:"inputs"`
	Formats    map[string]any                `json:"formats"`
	Cancel     string                        `json:"cancel"`
	ID         any                           `json:"id"`
	Cwd        string                        `json:"cwd"`
	Expect     struct {
		Outputs  map[string]map[string]any `json:"outputs"`
		Contents map[string]any            `json:"contents"`
		Request  map[string]any            `json:"request"`
		Progress map[string]any            `json:"progress"`
		Error    *struct {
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
		if v["$notFinite"] == true {
			return math.NaN()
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
	switch id := c.ID.(type) {
	case string:
		opts = append(opts, WithJobID(id))
	case map[string]any:
		if id["$notUtf8"] != true {
			t.Fatalf("id: %v", id)
		}
		opts = append(opts, WithJobID("\xff"))
	}
	var result *Result
	var err error
	if c.Fetch != "" {
		err = g.Fetch(ctx, FetchRequest{Kind: c.Fetch, Components: c.Components, Verify: c.Verify}, opts...)
	} else {
		inputs := resolveMedia(c.Inputs).(map[string]any)
		result, err = g.Run(ctx, Raw{Kind: c.Kind, Inputs: inputs, Formats: c.Formats}, opts...)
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
		checkOutputs(t, result, expect.Outputs)
	}
	for name, want := range expect.Contents {
		contains(t, name, readContents(t, result.Outputs[name]), normalize(want))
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

// checkOutputs checks that result holds exactly the outputs expected and that each file is whole.
func checkOutputs(t *testing.T, result *Result, expected map[string]map[string]any) {
	t.Helper()
	if want, got := sortedKeys(expected), sortedKeys(result.Outputs); !slices.Equal(want, got) {
		t.Fatalf("outputs: want %v, got %v", want, got)
	}
	for name, metadata := range expected {
		output := result.Outputs[name]
		checkMetadata(t, name, output, metadata)
		for _, f := range outputFiles(output) {
			checkFile(t, f)
		}
	}
}

// readContents is what the Read method of output returns.
func readContents(t *testing.T, output Output) any {
	t.Helper()
	if output == nil {
		t.Fatal("no output to read")
	}
	read := reflect.ValueOf(output).MethodByName("Read")
	if !read.IsValid() {
		t.Fatalf("%T has no Read", output)
	}
	got := read.Call(nil)
	if err, _ := reflect.TypeAssert[error](got[1]); err != nil {
		t.Fatal(err)
	}
	return normalize(got[0].Interface())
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

// checkMetadata compares the fields of output with the keys of expected regardless of case.
func checkMetadata(t *testing.T, name string, output Output, expected map[string]any) {
	t.Helper()
	fields := map[string]any{}
	for key, value := range normalize(output).(map[string]any) {
		fields[strings.ToLower(key)] = value
	}
	want := map[string]any{}
	for key, value := range expected {
		if key == "type" {
			if typed := newOutput(value.(string)); reflect.TypeOf(output) != reflect.TypeOf(typed) {
				t.Errorf("%s: want %T, got %T", name, typed, output)
			}
			continue
		}
		want[strings.ToLower(key)] = value
	}
	contains(t, name, fields, normalize(want))
}

func outputFiles(o Output) []*File {
	images, ok := o.(*Images)
	if !ok {
		return []*File{o.(interface{ file() *File }).file()}
	}
	files := make([]*File, len(images.Items))
	for i, item := range images.Items {
		files[i] = &item.File
	}
	return files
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
