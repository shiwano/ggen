package ggen

import (
	"context"
	"encoding/json"
	"errors"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"
	"time"
)

type sessionsJob struct {
	Kind       string         `json:"kind"`
	Inputs     map[string]any `json:"inputs"`
	Components map[string]any `json:"components"`
	ID         string         `json:"id"`
}

type sessionsStep struct {
	Write map[string]string `json:"write"`
	Serve *struct {
		ModelDir []string `json:"modelDir"`
		Host     *string  `json:"host"`
		APIKey   *string  `json:"apiKey"`
	} `json:"serve"`
	Open *struct {
		URL       *string  `json:"url"`
		ModelDir  []string `json:"modelDir"`
		Device    *int     `json:"device"`
		OutputTTL *int     `json:"outputTtl"`
		APIKey    *string  `json:"apiKey"`
	} `json:"open"`
	Run         *sessionsJob `json:"run"`
	Start       *sessionsJob `json:"start"`
	Cancel      *struct{}    `json:"cancel"`
	Kill        string       `json:"kill"`
	Close       *struct{}    `json:"close"`
	CloseServer *struct{}    `json:"closeServer"`
	WaitServer  *struct{}    `json:"waitServer"`
	Expect      struct {
		Error *struct {
			Code   Code    `json:"code"`
			Field  *string `json:"field"`
			Stderr string  `json:"stderr"`
		} `json:"error"`
		Cancelled bool                      `json:"cancelled"`
		URL       string                    `json:"url"`
		Outputs   map[string]map[string]any `json:"outputs"`
		Expires   bool                      `json:"expires"`
	} `json:"expect"`
}

type sessionsState struct {
	bin, dir string
	sessions []*GGen
	servers  []*Server
	cancel   context.CancelFunc
	done     chan error
}

func TestSessions(t *testing.T) {
	data, err := os.ReadFile(filepath.Join(root, "tests", "conformance", "sessions.json"))
	if err != nil {
		t.Fatal(err)
	}
	var file struct {
		Cases []struct {
			Name  string            `json:"name"`
			Steps []json.RawMessage `json:"steps"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(data, &file); err != nil {
		t.Fatal(err)
	}
	bin := testBinaryDir(t)
	for _, c := range file.Cases {
		t.Run(c.Name, func(t *testing.T) {
			t.Parallel()
			state := &sessionsState{bin: bin, dir: t.TempDir()}
			defer func() {
				for _, g := range slices.Backward(state.sessions) {
					_ = g.Close()
				}
				for _, server := range slices.Backward(state.servers) {
					_ = server.Close()
				}
			}()
			for i, raw := range c.Steps {
				text := strings.ReplaceAll(string(raw), "{dir}", filepath.ToSlash(state.dir))
				if len(state.servers) > 0 {
					text = strings.ReplaceAll(text, "{url}", last(state.servers).URL())
				}
				var s sessionsStep
				if err := json.Unmarshal([]byte(text), &s); err != nil {
					t.Fatal(err)
				}
				t.Logf("step %d", i)
				result, err := state.act(t, &s)
				checkSessionsStep(t, state, &s, result, err)
			}
		})
	}
}

func last[T any](items []T) T { return items[len(items)-1] }

func (state *sessionsState) run(ctx context.Context, job *sessionsJob, opts ...JobOption) (*Result, error) {
	inputs := map[string]any{}
	for key, value := range job.Inputs {
		if object, ok := value.(map[string]any); ok && object["$repeat"] != nil {
			value = strings.Repeat("a", int(object["$repeat"].(float64)))
		}
		inputs[key] = value
	}
	request := Raw{Kind: job.Kind, Inputs: inputs, Components: job.Components}
	return last(state.sessions).Run(ctx, request, append(opts, WithJobID(job.ID))...)
}

func (state *sessionsState) act(t *testing.T, s *sessionsStep) (*Result, error) {
	ctx := context.Background()
	local := func(modelDirs []string) []Option {
		if modelDirs == nil {
			modelDirs = []string{filepath.Join(state.dir, "models")}
		}
		return []Option{WithModelDir(modelDirs...), WithBackend("cpu"), WithEngine("fake")}
	}
	switch {
	case s.Write != nil:
		for name, text := range s.Write {
			path := filepath.Join(state.dir, name)
			if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
				t.Fatal(err)
			}
			if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
				t.Fatal(err)
			}
		}
	case s.Serve != nil:
		opts := append(local(s.Serve.ModelDir), WithBinaryDir(state.bin))
		if s.Serve.Host != nil {
			opts = append(opts, WithHost(*s.Serve.Host))
		}
		if s.Serve.APIKey != nil {
			opts = append(opts, WithAPIKey(*s.Serve.APIKey))
		}
		server, err := Serve(ctx, opts...)
		if err == nil {
			state.servers = append(state.servers, server)
		}
		return nil, err
	case s.Open != nil:
		opts := []Option{WithBinaryDir(state.bin)}
		if s.Open.URL == nil {
			opts = append(opts, local(s.Open.ModelDir)...)
		} else {
			opts = append(opts, WithURL(*s.Open.URL))
			if s.Open.ModelDir != nil {
				opts = append(opts, WithModelDir(s.Open.ModelDir...))
			}
		}
		if s.Open.Device != nil {
			opts = append(opts, WithDevice(*s.Open.Device))
		}
		if s.Open.OutputTTL != nil {
			opts = append(opts, WithOutputTTL(*s.Open.OutputTTL))
		}
		if s.Open.APIKey != nil {
			opts = append(opts, WithAPIKey(*s.Open.APIKey))
		}
		g, err := Open(ctx, opts...)
		if err == nil {
			state.sessions = append(state.sessions, g)
		}
		return nil, err
	case s.Run != nil:
		return state.run(ctx, s.Run)
	case s.Start != nil:
		running := make(chan struct{}, 1)
		ctx, state.cancel = context.WithCancel(ctx)
		done := make(chan error, 1)
		state.done = done
		go func() {
			_, err := state.run(ctx, s.Start, WithProgress(func(p Progress) {
				if p.Fraction != nil {
					select {
					case running <- struct{}{}:
					default:
					}
				}
			}))
			done <- err
		}()
		select {
		case <-running:
		case err := <-done:
			t.Fatalf("the job ended: %v", err)
		}
	case s.Cancel != nil:
		state.cancel()
		if err := <-state.done; !errors.Is(err, context.Canceled) {
			t.Fatalf("want context.Canceled, got %v", err)
		}
	case s.Kill != "":
		var pid int
		var done <-chan struct{}
		if s.Kill == "server" {
			server := last(state.servers)
			pid, done = server.PID(), server.Done()
		} else {
			g := last(state.sessions)
			pid, done = g.PID(), g.session.done
		}
		process, err := os.FindProcess(pid)
		if err != nil {
			t.Fatal(err)
		}
		if err := process.Kill(); err != nil {
			t.Fatal(err)
		}
		<-done
	case s.Close != nil:
		g := last(state.sessions)
		state.sessions = state.sessions[:len(state.sessions)-1]
		return nil, g.Close()
	case s.CloseServer != nil:
		// Close returns how the process exited, also when it died before.
		_ = last(state.servers).Close()
	case s.WaitServer != nil:
		return nil, last(state.servers).Wait()
	default:
		t.Fatal("a step without an action")
	}
	return nil, nil
}

func checkSessionsStep(t *testing.T, state *sessionsState, s *sessionsStep, result *Result, err error) {
	t.Helper()
	expect := s.Expect
	if expect.Cancelled {
		if !errors.Is(err, context.Canceled) {
			wantCode(t, err, CodeCancelled)
		}
		return
	}
	if want := expect.Error; want != nil {
		e := wantCode(t, err, want.Code)
		if want.Field != nil && e.Field != *want.Field {
			t.Errorf("field: want %s, got %s", *want.Field, e.Field)
		}
		if !regexp.MustCompile(want.Stderr).MatchString(e.Stderr) {
			t.Errorf("stderr %q does not match %q", e.Stderr, want.Stderr)
		}
		return
	}
	if err != nil {
		t.Fatal(err)
	}
	if expect.URL != "" {
		if url := last(state.servers).URL(); !regexp.MustCompile(expect.URL).MatchString(url) {
			t.Errorf("url %q does not match %q", url, expect.URL)
		}
	}
	if expect.Outputs != nil {
		checkOutputs(t, result, expect.Outputs)
	}
	if expect.Expires {
		deadline := time.Now().Add(30 * time.Second)
		for _, output := range result.Outputs {
			for _, f := range outputFiles(output) {
				path, err := f.Path()
				if err != nil {
					t.Fatal(err)
				}
				for exists(path) {
					if time.Now().After(deadline) {
						t.Fatalf("%s outlived outputTtl", path)
					}
					time.Sleep(50 * time.Millisecond)
				}
			}
		}
	}
}
