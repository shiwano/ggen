package ggen

import (
	"bufio"
	"context"
	"encoding/json"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"testing"
)

var (
	root       = mustAbs(filepath.Join("..", ".."))
	mediaDir   = filepath.Join(root, "tests", "conformance", "media")
	testBinary = binaryUnderTest()
)

func mustAbs(path string) string {
	abs, err := filepath.Abs(path)
	if err != nil {
		panic(err)
	}
	return abs
}

func binaryUnderTest() string {
	if bin := os.Getenv("GGEN_BIN"); bin != "" {
		return bin
	}
	name := "ggen"
	if runtime.GOOS == "windows" {
		name += ".exe"
	}
	return filepath.Join(root, "target", "debug", name)
}

// testBinaryDir is a binaryDir whose cpu backend, and metal on Apple Silicon, link to the binary under test.
func testBinaryDir(t testing.TB) string {
	dir := t.TempDir()
	p, err := platform()
	if err != nil {
		t.Fatal(err)
	}
	for _, backend := range []string{"cpu", "metal"} {
		if backend == "metal" && p != "darwin-arm64" {
			continue
		}
		exe := executable(filepath.Join(dir, ServerVersion), p, backend)
		if err := os.MkdirAll(filepath.Dir(exe), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.Symlink(testBinary, exe); err != nil {
			t.Fatal(err)
		}
	}
	return dir
}

// fakeOptions open a session of the fake engine on the binary under test.
func fakeOptions(t testing.TB) []Option {
	return []Option{WithBinaryDir(testBinaryDir(t)), WithModelDir(t.TempDir()), WithBackend("cpu"), WithEngine("fake")}
}

func openFake(t testing.TB, extra ...Option) *GGen {
	t.Helper()
	g, err := Open(context.Background(), append(fakeOptions(t), extra...)...)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = g.Close() })
	return g
}

// serve starts `ggen serve` with args and returns its port; it ends with the test.
func serve(t testing.TB, args []string, env ...string) int {
	t.Helper()
	cmd := exec.Command(testBinary, append([]string{"serve", "--exit-on-stdin-eof"}, args...)...)
	cmd.Env = append(os.Environ(), env...)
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
	var ready struct {
		Port int `json:"port"`
	}
	if err := json.Unmarshal(line, &ready); err != nil {
		t.Fatal(err)
	}
	return ready.Port
}

func asError(t testing.TB, err error) *Error {
	t.Helper()
	e, ok := err.(*Error)
	if !ok {
		t.Fatalf("want *Error, got %T: %v", err, err)
	}
	return e
}
