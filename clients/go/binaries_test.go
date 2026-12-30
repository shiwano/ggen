package ggen

import (
	"archive/zip"
	"bytes"
	"context"
	"crypto/rand"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"sync"
	"testing"
	"time"
)

type fixtures struct {
	Binaries map[string]struct {
		Devices []string `json:"devices"`
		Probe   bool     `json:"probe"`
		Exit    *int     `json:"exit"`
		Version string   `json:"version"`
		Print   string   `json:"print"`
		Session *struct {
			Start []json.RawMessage   `json:"start"`
			Reply [][]json.RawMessage `json:"reply"`
		} `json:"session"`
	} `json:"binaries"`
	Archives map[string]map[string]json.RawMessage `json:"archives"`
	Cases    []struct {
		Name  string            `json:"name"`
		Skip  []string          `json:"skip"`
		Steps []json.RawMessage `json:"steps"`
	} `json:"cases"`
}

type manifestSpec struct {
	Status   int                        `json:"status"`
	Version  string                     `json:"version"`
	Archives map[string]json.RawMessage `json:"archives"`
	Probe    string                     `json:"probe"`
}

type step struct {
	Release *manifestSpec     `json:"release"`
	Save    *manifestSpec     `json:"save"`
	Write   map[string]string `json:"write"`
	Remove  string            `json:"remove"`
	Age     map[string]int    `json:"age"`
	Resolve *struct {
		Backend       string `json:"backend"`
		Download      *bool  `json:"download"`
		PruneBinaries *bool  `json:"pruneBinaries"`
		IdleTimeout   int    `json:"idleTimeout"`
		Throw         bool   `json:"throw"`
	} `json:"resolve"`
	ListDevices *struct {
		Download *bool `json:"download"`
		Throw    bool  `json:"throw"`
	} `json:"listDevices"`
	Open *struct {
		Backend string `json:"backend"`
	} `json:"open"`
	Instances *struct{} `json:"instances"`
	Run       *struct {
		Kind   string         `json:"kind"`
		Inputs map[string]any `json:"inputs"`
		ID     string         `json:"id"`
	} `json:"run"`
	Bundle *struct {
		Models   []bundleModel `json:"models"`
		Platform string        `json:"platform"`
		Backends []string      `json:"backends"`
		Verify   bool          `json:"verify"`
	} `json:"bundle"`
	DefaultBinaryDir *struct {
		Env map[string]*string `json:"env"`
	} `json:"defaultBinaryDir"`
	Expect struct {
		Error *struct {
			Code    Code   `json:"code"`
			Message string `json:"message"`
		} `json:"error"`
		Thrown     bool                `json:"thrown"`
		Backend    *string             `json:"backend"`
		Path       *string             `json:"path"`
		Devices    []string            `json:"devices"`
		Files      map[string]string   `json:"files"`
		Downloaded string              `json:"downloaded"`
		Throttled  bool                `json:"throttled"`
		Requests   []string            `json:"requests"`
		Entries    map[string][]string `json:"entries"`
		Saved      *manifestSpec       `json:"saved"`
	} `json:"expect"`
}

// bundleModel is a kind, or {"kind"}, in a bundle step's models.
type bundleModel Model

func (m *bundleModel) UnmarshalJSON(data []byte) error {
	if json.Unmarshal(data, &m.Kind) == nil {
		return nil
	}
	return json.Unmarshal(data, (*Model)(m))
}

// release is the release server of the cases.
type release struct {
	*httptest.Server
	files    map[string][]byte
	mu       sync.Mutex
	manifest *manifestSpec
	body     []byte
	requests []string
}

func (r *release) ServeHTTP(w http.ResponseWriter, req *http.Request) {
	if name, ok := strings.CutPrefix(req.URL.Path, "/stalled/"); ok {
		body := r.files["/archives/"+name]
		w.Header().Set("Content-Length", strconv.Itoa(len(body)))
		_, _ = w.Write(body[:len(body)/2])
		w.(http.Flusher).Flush()
		<-req.Context().Done()
		return
	}
	r.mu.Lock()
	r.requests = append(r.requests, req.URL.Path)
	status, body := http.StatusNotFound, []byte(nil)
	switch {
	case req.URL.Path == "/v"+ServerVersion+"/manifest.json":
		if r.manifest != nil {
			status, body = r.manifest.Status, r.body
		}
	case strings.HasPrefix(req.URL.Path, "/status/"):
		status, _ = strconv.Atoi(strings.TrimPrefix(req.URL.Path, "/status/"))
	default:
		if file, ok := r.files[req.URL.Path]; ok {
			status, body = http.StatusOK, file
		}
	}
	r.mu.Unlock()
	w.Header().Set("Content-Length", strconv.Itoa(len(body)))
	w.WriteHeader(status)
	_, _ = w.Write(body)
}

func (f *fixtures) script(name string) []byte {
	binary := f.Binaries[name]
	lines := []string{"#!/bin/sh"}
	if binary.Probe {
		lines = append(lines, "[ $# -eq 0 ] || exit 2")
	}
	if binary.Exit != nil {
		lines = append(lines, fmt.Sprintf("exit %d", *binary.Exit))
	}
	version := binary.Version
	if version == "" {
		version = ServerVersion
	}
	devices := []map[string]any{}
	for _, b := range binary.Devices {
		devices = append(devices, map[string]any{"backend": b, "index": 0, "name": b, "memoryTotal": 1})
	}
	listed, _ := json.Marshal(map[string]any{"devices": devices})
	lines = append(lines, fmt.Sprintf(`[ "$1" = --version ] && { echo "ggen %s"; exit; }`, version))
	if binary.Print != "" {
		lines = append(lines, "echo "+shellQuote(binary.Print))
	} else if binary.Session != nil {
		lines = append(lines, `[ "$1" = session ] || exit 2`)
		for _, line := range binary.Session.Start {
			lines = append(lines, fmt.Sprintf(`printf '%%s\n' %s`, shellQuote(string(compact(line)))))
		}
		for _, answer := range binary.Session.Reply {
			lines = append(lines, "read -r line")
			for _, line := range answer {
				lines = append(lines, fmt.Sprintf(`printf '%%s\n' %s`, shellQuote(string(compact(line)))))
			}
		}
	} else {
		lines = append(lines, fmt.Sprintf("echo '%s'", listed))
	}
	return []byte(strings.Join(lines, "\n") + "\n")
}

func shellQuote(text string) string {
	return "'" + strings.ReplaceAll(text, "'", `'\''`) + "'"
}

func compact(data json.RawMessage) []byte {
	var buf bytes.Buffer
	_ = json.Compact(&buf, data)
	return buf.Bytes()
}

func (f *fixtures) files(t *testing.T) map[string][]byte {
	files := map[string][]byte{}
	for name := range f.Binaries {
		files["/binaries/"+name] = f.script(name)
	}
	for name, archive := range f.Archives {
		var buf bytes.Buffer
		w := zip.NewWriter(&buf)
		for _, path := range sortedKeys(archive) {
			var binary string
			var text struct {
				Text   string `json:"text"`
				Random int    `json:"random"`
			}
			header := &zip.FileHeader{Name: path, Method: zip.Deflate}
			var data []byte
			if json.Unmarshal(archive[path], &binary) == nil {
				header.SetMode(0o755)
				data = f.script(binary)
			} else if err := json.Unmarshal(archive[path], &text); err == nil {
				header.SetMode(0o644)
				data = []byte(text.Text)
				if text.Random > 0 {
					random := make([]byte, (text.Random+1)/2)
					_, _ = rand.Read(random)
					data = []byte(hex.EncodeToString(random)[:text.Random])
				}
			}
			out, err := w.CreateHeader(header)
			if err != nil {
				t.Fatal(err)
			}
			_, _ = out.Write(data)
		}
		if err := w.Close(); err != nil {
			t.Fatal(err)
		}
		files["/archives/"+name+".zip"] = buf.Bytes()
	}
	return files
}

func sortedKeys[V any](m map[string]V) []string {
	keys := make([]string, 0, len(m))
	for key := range m {
		keys = append(keys, key)
	}
	slices.Sort(keys)
	return keys
}

func (r *release) entry(spec json.RawMessage, path func(string) string) map[string]any {
	var name string
	var object struct {
		Archive string `json:"archive"`
		SHA256  string `json:"sha256"`
		Status  int    `json:"status"`
		Stalled string `json:"stalled"`
	}
	if json.Unmarshal(spec, &name) != nil {
		_ = json.Unmarshal(spec, &object)
		if object.Status != 0 {
			return map[string]any{"url": fmt.Sprintf("%s/status/%d", r.URL, object.Status), "sha256": strings.Repeat("0", 64), "size": 1}
		}
		name = object.Archive
		if object.Stalled != "" {
			name = object.Stalled
		}
	}
	body := r.files[path(name)]
	digest := object.SHA256
	if digest == "" {
		sum := sha256.Sum256(body)
		digest = hex.EncodeToString(sum[:])
	}
	url := r.URL + path(name)
	if object.Stalled != "" {
		url = r.URL + "/stalled/" + name + ".zip"
	}
	return map[string]any{"url": url, "sha256": digest, "size": len(body)}
}

func (r *release) manifestOf(spec *manifestSpec, p string) any {
	archives := map[string]any{}
	for backend, archive := range spec.Archives {
		archives[p+"-"+backend] = r.entry(archive, func(name string) string { return "/archives/" + name + ".zip" })
	}
	version := spec.Version
	if version == "" {
		version = ServerVersion
	}
	m := map[string]any{"version": version, "archives": archives}
	if spec.Probe != "" {
		probe, _ := json.Marshal(spec.Probe)
		m["probes"] = map[string]any{p: r.entry(probe, func(name string) string { return "/binaries/" + name })}
	}
	return normalize(m)
}

func TestBinaries(t *testing.T) {
	data, err := os.ReadFile(filepath.Join(root, "tests", "conformance", "binaries.json"))
	if err != nil {
		t.Fatal(err)
	}
	var f fixtures
	if err := json.Unmarshal(data, &f); err != nil {
		t.Fatal(err)
	}
	p, err := platform()
	if err != nil {
		t.Fatal(err)
	}
	files := f.files(t)
	runner := testBinaryDir(t)
	for _, c := range f.Cases {
		t.Run(c.Name, func(t *testing.T) {
			if slices.ContainsFunc(c.Skip, func(prefix string) bool { return strings.HasPrefix(p, prefix) }) {
				t.Skip("not on " + p)
			}
			r := &release{files: files}
			r.Server = httptest.NewServer(r)
			defer r.Close()
			dir := t.TempDir()
			var sessions []*GGen
			defer func() {
				for _, g := range slices.Backward(sessions) {
					_ = g.Close()
				}
			}()
			for i, raw := range c.Steps {
				text := strings.NewReplacer("{platform}", p, "{version}", ServerVersion, "{binaryDir}", filepath.ToSlash(dir)).
					Replace(string(raw))
				var s step
				if err := json.Unmarshal([]byte(text), &s); err != nil {
					t.Fatal(err)
				}
				t.Logf("step %d", i)
				runStep(t, r, &s, dir, p, runner, &sessions)
			}
		})
	}
}

// thrownByOnDownload is what onDownload panics with in a step that throws.
var thrownByOnDownload = errors.New("thrown by onDownload")

func runStep(t *testing.T, r *release, s *step, dir, p, runner string, sessions *[]*GGen) {
	if s.Release != nil {
		r.mu.Lock()
		r.manifest = s.Release
		if s.Release.Status == 0 {
			r.manifest = &manifestSpec{Status: http.StatusOK}
			r.body, _ = json.Marshal(r.manifestOf(s.Release, p))
		}
		r.mu.Unlock()
	}
	versionDir := filepath.Join(dir, ServerVersion)
	if s.Save != nil {
		body, _ := json.Marshal(r.manifestOf(s.Save, p))
		if err := os.MkdirAll(versionDir, 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(versionDir, "manifest.json"), body, 0o644); err != nil {
			t.Fatal(err)
		}
	}
	for path, text := range s.Write {
		path = filepath.Join(dir, path)
		if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	if s.Remove != "" {
		if err := os.RemoveAll(filepath.Join(dir, s.Remove)); err != nil {
			t.Fatal(err)
		}
	}
	for path, seconds := range s.Age {
		at := time.Now().Add(-time.Duration(seconds) * time.Second)
		if err := os.Chtimes(filepath.Join(dir, path), at, at); err != nil {
			t.Fatal(err)
		}
	}
	r.mu.Lock()
	r.requests = nil
	r.mu.Unlock()

	var reports []DownloadProgress
	var at []time.Time
	throws := (s.Resolve != nil && s.Resolve.Throw) || (s.ListDevices != nil && s.ListDevices.Throw)
	o := binaryOptions{
		binaryDir: dir,
		releases:  r.URL,
		onDownload: func(d DownloadProgress) {
			if throws {
				panic(thrownByOnDownload)
			}
			reports = append(reports, d)
			at = append(at, time.Now())
		},
	}
	var res resolved
	var listed []Device
	var err error
	var thrown any
	ctx := context.Background()
	func() {
		if s.Expect.Thrown {
			defer func() { thrown = recover() }()
		}
		switch {
		case s.Resolve != nil:
			o.download = s.Resolve.Download == nil || *s.Resolve.Download
			if s.Resolve.IdleTimeout != 0 {
				defer func(previous time.Duration) { bodyIdleTimeout = previous }(bodyIdleTimeout)
				bodyIdleTimeout = time.Duration(s.Resolve.IdleTimeout) * time.Millisecond
			}
			o.keepBinaries = s.Resolve.PruneBinaries != nil && !*s.Resolve.PruneBinaries
			res, err = resolveBinary(ctx, o, s.Resolve.Backend)
		case s.ListDevices != nil:
			o.download = s.ListDevices.Download == nil || *s.ListDevices.Download
			listed, err = listDevices(ctx, o)
		case s.Bundle != nil:
			var models []Model
			for _, m := range s.Bundle.Models {
				models = append(models, Model(m))
			}
			o := BundleOptions{Models: models, Platform: s.Bundle.Platform, Backends: s.Bundle.Backends, ModelDirs: []string{t.TempDir()}, Verify: s.Bundle.Verify}
			if s.Bundle.Backends != nil {
				o.BinaryDir = dir
			}
			err = bundle(ctx, o, bundleRunner{binaryDir: runner, backend: "cpu", releases: r.URL, engine: "fake"})
		case s.DefaultBinaryDir != nil:
			for name, value := range s.DefaultBinaryDir.Env {
				if value == nil {
					t.Setenv(name, "")
					os.Unsetenv(name)
				} else {
					t.Setenv(name, *value)
				}
			}
			res.path, err = defaultBinaryDir()
		case s.Open != nil:
			var g *GGen
			g, err = Open(ctx, WithBinaryDir(dir), WithBackend(s.Open.Backend), withReleases(r.URL))
			if err == nil {
				*sessions = append(*sessions, g)
			}
		case s.Instances != nil:
			_, err = Instances(ctx, WithBinaryDir(dir))
		case s.Run != nil:
			_, err = (*sessions)[len(*sessions)-1].Run(ctx, Raw{Kind: s.Run.Kind, Inputs: s.Run.Inputs}, WithJobID(s.Run.ID))
		}
	}()

	e := s.Expect
	if e.Thrown {
		if thrown != thrownByOnDownload {
			t.Fatalf("want what onDownload threw, got %v (%v)", thrown, err)
		}
	} else if e.Error != nil {
		got := asError(t, err)
		if got.Code != e.Error.Code {
			t.Fatalf("code: want %s, got %s (%s)", e.Error.Code, got.Code, got.Message)
		}
		if e.Error.Message != "" && !regexp.MustCompile(e.Error.Message).MatchString(got.Message) {
			t.Fatalf("message %q does not match %q", got.Message, e.Error.Message)
		}
	} else if err != nil {
		t.Fatal(err)
	}
	if e.Backend != nil && res.backend != *e.Backend {
		t.Errorf("backend: want %s, got %s", *e.Backend, res.backend)
	}
	if e.Path != nil {
		if filepath.Clean(filepath.FromSlash(*e.Path)) != filepath.Clean(res.path) {
			t.Errorf("path: want %s, got %s", *e.Path, res.path)
		}
		if s.Resolve != nil && !isWindows() {
			if info, err := os.Stat(res.path); err != nil || info.Mode()&0o111 == 0 {
				t.Errorf("%s is not executable", res.path)
			}
		}
	}
	if e.Devices != nil {
		want := make([]Device, len(e.Devices))
		for i, b := range e.Devices {
			want[i] = Device{Backend: b, Index: 0, Name: b, MemoryTotal: 1}
		}
		if !reflect.DeepEqual(want, listed) {
			t.Errorf("devices: want %v, got %v", want, listed)
		}
	}
	for path, text := range e.Files {
		data, err := os.ReadFile(filepath.Join(dir, path))
		if err != nil || string(data) != text {
			t.Errorf("%s: want %q, got %q (%v)", path, text, data, err)
		}
	}
	if e.Downloaded != "" {
		size := int64(len(r.files["/archives/"+e.Downloaded+".zip"]))
		var downloaded *DownloadProgress
		if len(reports) > 0 {
			downloaded = &reports[len(reports)-1]
		}
		if downloaded == nil || downloaded.Completed != size || downloaded.Total != size {
			t.Errorf("downloaded: want %d, got %+v", size, downloaded)
		}
	}
	if e.Throttled {
		if len(reports) == 0 || reports[0].Completed >= reports[0].Total {
			t.Errorf("throttled: the first report does not precede the end: %+v", reports)
		}
		for i := 1; i < len(at)-1; i++ {
			if gap := at[i].Sub(at[i-1]); gap < 250*time.Millisecond {
				t.Errorf("throttled: report %d came %v after the one before", i, gap)
			}
		}
	}
	if e.Requests != nil {
		r.mu.Lock()
		requests := append([]string{}, r.requests...)
		r.mu.Unlock()
		if !slices.Equal(e.Requests, requests) {
			t.Errorf("requests: want %v, got %v", e.Requests, requests)
		}
	}
	for sub, entries := range e.Entries {
		names, _ := os.ReadDir(filepath.Join(dir, sub))
		var got []string
		for _, name := range names {
			got = append(got, name.Name())
		}
		want := slices.Clone(entries)
		slices.Sort(want)
		if !slices.Equal(want, got) {
			t.Errorf("entries of %s: want %v, got %v", sub, want, got)
		}
	}
	if e.Saved != nil {
		data, err := os.ReadFile(filepath.Join(versionDir, "manifest.json"))
		if err != nil {
			t.Fatal(err)
		}
		var saved any
		if err := json.Unmarshal(data, &saved); err != nil {
			t.Fatal(err)
		}
		if want := r.manifestOf(e.Saved, p); !reflect.DeepEqual(want, saved) {
			t.Errorf("saved: want %v, got %v", want, saved)
		}
	}
}

func TestProbeWithASpaceInItsPathRunsWithoutArguments(t *testing.T) {
	dir := filepath.Join(t.TempDir(), "with space")
	if err := os.MkdirAll(dir, 0o755); err != nil {
		t.Fatal(err)
	}
	probe := filepath.Join(dir, "a probe")
	script := "#!/bin/sh\n[ $# -eq 0 ] || exit 2\necho '{\"devices\":[{\"backend\":\"cpu\",\"index\":0,\"name\":\"cpu\",\"memoryTotal\":1}]}'\n"
	if err := os.WriteFile(probe, []byte(script), 0o755); err != nil {
		t.Fatal(err)
	}
	listed, err := probeDevices(context.Background(), probe)
	if err != nil || len(listed) != 1 || listed[0].Backend != "cpu" {
		t.Fatalf("got %v, %v", listed, err)
	}
}

func TestSavedManifestWithInvalidUTF8IsUnreadable(t *testing.T) {
	dir := t.TempDir()
	text := fmt.Sprintf(`{"version":%q,"archives":{"x":{"url":"http://a/`+"\xff"+`","sha256":%q,"size":1}}}`,
		ServerVersion, strings.Repeat("0", 64))
	if err := os.WriteFile(filepath.Join(dir, "manifest.json"), []byte(text), 0o644); err != nil {
		t.Fatal(err)
	}
	if m, err := savedManifest(dir, ServerVersion); m != nil || err != nil {
		t.Fatalf("got %v, %v", m, err)
	}
}

func TestThePackageRunsTheServerOfThisTreeAndSharesItsMajorAndMinor(t *testing.T) {
	cargo, err := os.ReadFile(filepath.Join(root, "Cargo.toml"))
	if err != nil {
		t.Fatal(err)
	}
	match := regexp.MustCompile(`(?ms)^\[package\][^\[]*?^version = "([^"]+)"`).FindSubmatch(cargo)
	if match == nil || string(match[1]) != ServerVersion {
		t.Fatalf("Cargo.toml is %s, ServerVersion %s", match[1], ServerVersion)
	}
	client, server := strings.Split(Version, "."), strings.Split(ServerVersion, ".")
	clientPatch, _ := strconv.Atoi(client[2])
	serverPatch, _ := strconv.Atoi(server[2])
	if !slices.Equal(client[:2], server[:2]) || clientPatch < serverPatch {
		t.Fatalf("Version %s must keep the major and minor of ServerVersion %s and a patch not below it", Version, ServerVersion)
	}
}

func TestABodyFailsOnlyWhenItSendsNothingForTheIdleTimeout(t *testing.T) {
	defer func(previous time.Duration) { bodyIdleTimeout = previous }(bodyIdleTimeout)
	bodyIdleTimeout = 300 * time.Millisecond
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		for range 8 {
			_, _ = w.Write([]byte("x"))
			w.(http.Flusher).Flush()
			select {
			case <-time.After(100 * time.Millisecond):
			case <-r.Context().Done():
				return
			}
		}
		if r.URL.Path == "/stall" {
			<-r.Context().Done()
		}
	}))
	defer server.Close()
	var body []byte
	err := httpGet(context.Background(), server.URL+"/trickle", func(r io.Reader) (err error) {
		body, err = io.ReadAll(r)
		return err
	})
	if err != nil || string(body) != "xxxxxxxx" {
		t.Fatalf("a body slower in total than the idle timeout: %q, %v", body, err)
	}
	body = nil
	err = httpGet(context.Background(), server.URL+"/trickle", func(r io.Reader) error {
		for {
			time.Sleep(400 * time.Millisecond)
			b := make([]byte, 64)
			n, err := r.Read(b)
			body = append(body, b[:n]...)
			if err == io.EOF {
				return nil
			} else if err != nil {
				return err
			}
		}
	})
	if err != nil || string(body) != "xxxxxxxx" {
		t.Fatalf("a reader slower between reads than the idle timeout: %q, %v", body, err)
	}
	ctx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	err = httpGet(ctx, server.URL+"/stall", func(r io.Reader) error {
		_, err := io.Copy(io.Discard, r)
		return err
	})
	if err == nil || !strings.Contains(err.Error(), "no data for 300ms") {
		t.Fatalf("a stalled body: want no data for 300ms, got %v", err)
	}
}

func TestAnEndedContextStopsTheDownloadWithItsError(t *testing.T) {
	ctx, cancel := context.WithCancel(context.Background())
	stalled := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		cancel()
		<-r.Context().Done()
	}))
	defer stalled.Close()
	_, err := resolveBinary(ctx, binaryOptions{binaryDir: t.TempDir(), download: true, releases: stalled.URL}, "cpu")
	if !errors.Is(err, context.Canceled) {
		t.Fatalf("want context.Canceled, got %v", err)
	}
}
