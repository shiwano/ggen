package ggen

import (
	"bufio"
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"io"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"slices"
	"testing"
	"time"
)

const conformanceKey = "conformance-key"

type runpodStep struct {
	Fake json.RawMessage `json:"fake"`
	Open *struct {
		GPU           json.RawMessage `json:"gpu"`
		Name          string          `json:"name"`
		ContainerDisk *int            `json:"containerDisk"`
		UnusedTimeout *int            `json:"unusedTimeout"`
		APIKey        string          `json:"apiKey"`
		HFToken       *string         `json:"hfToken"`
		CivitaiToken  *string         `json:"civitaiToken"`
		GGenAPIKey    *string         `json:"ggenApiKey"`
	} `json:"open"`
	Connect *struct {
		Name       string  `json:"name"`
		GGenAPIKey *string `json:"ggenApiKey"`
	} `json:"connect"`
	Run *struct {
		Kind   string         `json:"kind"`
		Inputs map[string]any `json:"inputs"`
	} `json:"run"`
	Close     *struct{} `json:"close"`
	Instances *struct {
		APIKey string `json:"apiKey"`
	} `json:"instances"`
	Stop *struct {
		Names  []string `json:"names"`
		Force  bool     `json:"force"`
		APIKey string   `json:"apiKey"`
	} `json:"stop"`
	Expect struct {
		Error *struct {
			Code    Code    `json:"code"`
			Message *string `json:"message"`
		} `json:"error"`
		Provision []string                  `json:"provision"`
		Outputs   map[string]map[string]any `json:"outputs"`
		Instances []any                     `json:"instances"`
		Stopped   []any                     `json:"stopped"`
		Created   []any                     `json:"created"`
		Pods      []any                     `json:"pods"`
	} `json:"expect"`
}

type runpodStepResult struct {
	provision []string
	outputs   *Result
	instances []Instance
}

// fakeRunpod is a `ggen-fake-provider runpod` that ggen talks to until the test ends.
type fakeRunpod struct {
	t       *testing.T
	control string
}

func startFakeRunpod(t *testing.T) *fakeRunpod {
	t.Helper()
	name := "ggen-fake-provider"
	if runtime.GOOS == "windows" {
		name += ".exe"
	}
	cmd := exec.Command(filepath.Join(root, "target", "debug", name),
		"runpod", "--ggen", testBinary, "--api-key", conformanceKey, "--lease-ttl", "1")
	cmd.Stderr = os.Stderr
	stdin, err := cmd.StdinPipe()
	if err != nil {
		t.Fatal(err)
	}
	stdout, err := cmd.StdoutPipe()
	if err != nil {
		t.Fatal(err)
	}
	if err := cmd.Start(); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		stdin.Close()
		_ = cmd.Wait()
	})
	line, err := bufio.NewReader(stdout).ReadBytes('\n')
	if err != nil {
		t.Fatal(err)
	}
	var started struct {
		Env     map[string]string `json:"env"`
		Control string            `json:"control"`
	}
	if err := json.Unmarshal(line, &started); err != nil {
		t.Fatal(err)
	}
	for key, value := range started.Env {
		t.Setenv(key, value)
	}
	t.Setenv(runpodAPIKeyEnv, conformanceKey)
	return &fakeRunpod{t: t, control: started.Control}
}

func (f *fakeRunpod) call(method, path string, body any) any {
	f.t.Helper()
	var reader io.Reader
	if body != nil {
		data, err := json.Marshal(body)
		if err != nil {
			f.t.Fatal(err)
		}
		reader = bytes.NewReader(data)
	}
	req, err := http.NewRequest(method, f.control+"/"+path, reader)
	if err != nil {
		f.t.Fatal(err)
	}
	res, err := http.DefaultClient.Do(req)
	if err != nil {
		f.t.Fatal(err)
	}
	defer res.Body.Close()
	data, err := io.ReadAll(res.Body)
	if err != nil {
		f.t.Fatal(err)
	}
	if res.StatusCode != http.StatusOK {
		f.t.Fatalf("%s %s: %d %s", method, path, res.StatusCode, data)
	}
	var out any
	if err := json.Unmarshal(data, &out); err != nil {
		f.t.Fatal(err)
	}
	return out
}

func (f *fakeRunpod) pods() []any {
	f.t.Helper()
	pods, _ := f.call("GET", "instances", nil).([]any)
	return pods
}

func (f *fakeRunpod) patch(state any) { f.t.Helper(); f.call("PATCH", "state", state) }

func containsAll(t *testing.T, path string, actual any, expected []any) {
	t.Helper()
	got, _ := normalize(actual).([]any)
	if len(got) != len(expected) {
		t.Fatalf("%s: want %d items, got %v", path, len(expected), got)
	}
	for i := range expected {
		contains(t, path, got[i], normalize(expected[i]))
	}
}

func TestRunpodConformance(t *testing.T) {
	data, err := os.ReadFile(filepath.Join(root, "tests", "conformance", "runpod.json"))
	if err != nil {
		t.Fatal(err)
	}
	var file struct {
		Cases []struct {
			Name  string       `json:"name"`
			Steps []runpodStep `json:"steps"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(data, &file); err != nil {
		t.Fatal(err)
	}
	bin := testBinaryDir(t)
	for _, c := range file.Cases {
		t.Run(c.Name, func(t *testing.T) {
			fake := startFakeRunpod(t)
			var sessions []*GGen
			defer func() {
				for _, g := range slices.Backward(sessions) {
					_ = g.Close()
				}
			}()
			for i, s := range c.Steps {
				result, err := runRunpodStep(t, s, bin, fake, &sessions)
				checkRunpodStep(t, i, s, result, err, fake)
			}
		})
	}
}

func runRunpodStep(t *testing.T, s runpodStep, bin string, fake *fakeRunpod, sessions *[]*GGen) (runpodStepResult, error) {
	ctx := context.Background()
	var r runpodStepResult
	switch {
	case s.Fake != nil:
		var state any
		if err := json.Unmarshal(s.Fake, &state); err != nil {
			t.Fatal(err)
		}
		fake.patch(state)
		return r, nil
	case s.Open != nil:
		var gpu []string
		if json.Unmarshal(s.Open.GPU, &gpu) != nil {
			var one string
			if err := json.Unmarshal(s.Open.GPU, &one); err != nil {
				t.Fatal(err)
			}
			gpu = []string{one}
		}
		opts := []Option{
			WithBinaryDir(bin),
			WithRunpod(Runpod{
				GPU: gpu, Name: s.Open.Name, ContainerDisk: s.Open.ContainerDisk,
				UnusedTimeout: s.Open.UnusedTimeout, APIKey: s.Open.APIKey,
			}),
			WithProvision(func(p Provision) {
				if len(r.provision) == 0 || r.provision[len(r.provision)-1] != p.Status {
					r.provision = append(r.provision, p.Status)
				}
			}),
		}
		if s.Open.HFToken != nil {
			opts = append(opts, WithHFToken(*s.Open.HFToken))
		}
		if s.Open.CivitaiToken != nil {
			opts = append(opts, WithCivitaiToken(*s.Open.CivitaiToken))
		}
		if s.Open.GGenAPIKey != nil {
			opts = append(opts, WithAPIKey(*s.Open.GGenAPIKey))
		}
		g, err := Open(ctx, opts...)
		if err == nil {
			*sessions = append(*sessions, g)
		}
		return r, err
	case s.Connect != nil:
		instances, err := Instances(ctx, WithBinaryDir(bin))
		if err != nil {
			t.Fatal(err)
		}
		i := slices.IndexFunc(instances, func(i Instance) bool { return i.Name == s.Connect.Name })
		if i < 0 {
			t.Fatalf("no instance named %s", s.Connect.Name)
		}
		opts := []Option{WithBinaryDir(bin), WithURL(instances[i].URL)}
		if s.Connect.GGenAPIKey != nil {
			opts = append(opts, WithAPIKey(*s.Connect.GGenAPIKey))
		}
		g, err := Open(ctx, opts...)
		if err == nil {
			*sessions = append(*sessions, g)
		}
		return r, err
	case s.Run != nil:
		g := (*sessions)[len(*sessions)-1]
		result, err := g.Run(ctx, Raw{Kind: s.Run.Kind, Inputs: s.Run.Inputs})
		r.outputs = result
		return r, err
	case s.Close != nil:
		last := len(*sessions) - 1
		g := (*sessions)[last]
		*sessions = (*sessions)[:last]
		return r, g.Close()
	case s.Instances != nil:
		var err error
		r.instances, err = Instances(ctx, WithBinaryDir(bin), WithRunpod(Runpod{APIKey: s.Instances.APIKey}))
		return r, err
	case s.Stop != nil:
		var err error
		r.instances, err = StopInstances(ctx, s.Stop.Names, s.Stop.Force, WithBinaryDir(bin), WithRunpod(Runpod{APIKey: s.Stop.APIKey}))
		return r, err
	}
	t.Fatal("a step without an action")
	return r, nil
}

func checkRunpodStep(t *testing.T, i int, s runpodStep, r runpodStepResult, err error, fake *fakeRunpod) {
	t.Helper()
	expect := s.Expect
	if expect.Error != nil {
		e := asError(t, err)
		if e.Code != expect.Error.Code {
			t.Fatalf("step %d: want %s, got %s: %s", i, expect.Error.Code, e.Code, e.Message)
		}
		if expect.Error.Message != nil && !regexp.MustCompile(*expect.Error.Message).MatchString(e.Message) {
			t.Fatalf("step %d: message %q does not match %q", i, e.Message, *expect.Error.Message)
		}
	} else if err != nil {
		t.Fatalf("step %d: %v", i, err)
	}
	if expect.Provision != nil && !slices.Equal(r.provision, expect.Provision) {
		t.Errorf("step %d: provision: want %v, got %v", i, expect.Provision, r.provision)
	}
	if expect.Outputs != nil {
		for name, metadata := range expect.Outputs {
			output, ok := r.outputs.Outputs[name]
			if !ok {
				t.Fatalf("step %d: no output %s", i, name)
			}
			contains(t, name, outputView(output), normalize(metadata))
		}
	}
	if expect.Instances != nil {
		containsAll(t, "instances", r.instances, expect.Instances)
	}
	if expect.Stopped != nil {
		containsAll(t, "stopped", r.instances, expect.Stopped)
	}
	if expect.Created != nil {
		containsAll(t, "created", fake.call("GET", "created", nil), expect.Created)
	}
	if expect.Pods != nil {
		containsAll(t, "pods", fake.pods(), expect.Pods)
	}
}

func TestRunpodPodOfASessionThatExitsUnexpectedlyStopsOnceItsLeaseExpires(t *testing.T) {
	ctx := context.Background()
	fake := startFakeRunpod(t)
	fake.patch(map[string]any{"placeable": []string{"A"}})
	bin := testBinaryDir(t)
	g, err := Open(ctx, WithBinaryDir(bin), WithRunpod(Runpod{GPU: []string{"A"}, Name: "crash"}))
	if err != nil {
		t.Fatal(err)
	}
	if err := g.session.cmd.Process.Kill(); err != nil {
		t.Fatal(err)
	}
	_ = g.Close()
	if n := len(fake.pods()); n != 1 {
		t.Fatalf("pods: %d", n)
	}
	time.Sleep(1500 * time.Millisecond)
	stopped, err := StopInstances(ctx, []string{"crash"}, false, WithBinaryDir(bin))
	if err != nil {
		t.Fatal(err)
	}
	if len(stopped) != 1 || stopped[0].Name != "crash" {
		t.Fatalf("stopped: %+v", stopped)
	}
	if pods := fake.pods(); len(pods) != 0 {
		t.Fatalf("pods: %v", pods)
	}
}

func TestRunpodCancellingOpenInProvisionStopsThePod(t *testing.T) {
	fake := startFakeRunpod(t)
	fake.patch(map[string]any{"placeable": []string{"A"}})
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	_, err := Open(ctx, WithBinaryDir(testBinaryDir(t)), WithRunpod(Runpod{GPU: []string{"A"}}), WithProvision(func(Provision) { cancel() }))
	if !errors.Is(err, context.Canceled) {
		t.Fatalf("want a cancellation, got %v", err)
	}
	for range 100 {
		if len(fake.pods()) == 0 {
			return
		}
		time.Sleep(100 * time.Millisecond)
	}
	t.Fatalf("pods: %v", fake.pods())
}

func TestRunpodOptionsOfAnotherModeOrOutOfRangeAreRefusedOnTheirField(t *testing.T) {
	ctx := context.Background()
	bin := testBinaryDir(t)
	a := []string{"A"}
	n := func(v int) *int { return &v }
	cases := []struct {
		opts  []Option
		field string
	}{
		{[]Option{WithRunpod(Runpod{GPU: a}), WithModelDir(t.TempDir())}, "modelDir"},
		{[]Option{WithRunpod(Runpod{GPU: a}), WithURL("http://x")}, "url"},
		{[]Option{WithRunpod(Runpod{GPU: a, Name: "Bad"})}, "runpod.name"},
		{[]Option{WithRunpod(Runpod{})}, "runpod.gpu"},
		{[]Option{WithRunpod(Runpod{GPU: []string{"A", ""}})}, "runpod.gpu"},
		{[]Option{WithRunpod(Runpod{GPU: a, ContainerDisk: n(0)})}, "runpod.containerDisk"},
		{[]Option{WithRunpod(Runpod{GPU: a, UnusedTimeout: n(59)})}, "runpod.unusedTimeout"},
		{[]Option{WithProvision(func(Provision) {})}, "onProvision"},
		{[]Option{WithURL("http://x"), WithProvision(func(Provision) {})}, "onProvision"},
	}
	for _, c := range cases {
		_, err := Open(ctx, append([]Option{WithBinaryDir(bin)}, c.opts...)...)
		if e := wantCode(t, err, CodeInputInvalid); e.Field != c.field {
			t.Errorf("want field %s, got %+v", c.field, e)
		}
	}
	_, err := Serve(ctx, WithBinaryDir(bin), WithRunpod(Runpod{GPU: a}))
	if e := wantCode(t, err, CodeInputInvalid); e.Field != "runpod" || e.Message != "runpod: only with Open" {
		t.Errorf("got %+v", e)
	}
	_, err = StopInstances(ctx, []string{"Bad"}, false, WithBinaryDir(bin))
	if e := wantCode(t, err, CodeInputInvalid); e.Field != "names" {
		t.Errorf("got %+v", e)
	}
	_, err = Serve(t.Context(), WithOutputTTL(60))
	if e := wantCode(t, err, CodeInputInvalid); e.Field != "outputTtl" {
		t.Fatalf("field %q", e.Field)
	}
}

func TestRunpodPanicInProvisionStopsThePod(t *testing.T) {
	fake := startFakeRunpod(t)
	fake.patch(map[string]any{"placeable": []string{"A"}})
	bin := testBinaryDir(t)
	goroutines := runtime.NumGoroutine()
	thrown := errors.New("from WithProvision")
	recovered := func() (r any) {
		defer func() { r = recover() }()
		_, _ = Open(context.Background(), WithBinaryDir(bin), WithRunpod(Runpod{GPU: []string{"A"}}), WithProvision(func(Provision) { panic(thrown) }))
		return nil
	}()
	if recovered != thrown {
		t.Fatalf("recovered %v", recovered)
	}
	if pods := fake.pods(); len(pods) != 0 {
		t.Fatalf("pods: %v", pods)
	}
	for range 100 {
		if runtime.NumGoroutine() <= goroutines {
			return
		}
		time.Sleep(10 * time.Millisecond)
	}
	t.Fatalf("goroutines: %d, before %d", runtime.NumGoroutine(), goroutines)
}
