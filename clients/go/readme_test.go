package ggen

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// TestTheGoExamplesOfTheReadmesBuild builds each Go block of the READMEs; a block without a package
// clause is the body of a function that returns an error.
func TestTheGoExamplesOfTheReadmesBuild(t *testing.T) {
	module, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	goMod := fmt.Sprintf("module readme\n\ngo 1.27\n\nrequire github.com/shiwano/ggen/clients/go v0.0.0\n\nreplace github.com/shiwano/ggen/clients/go => %s\n", module)
	if err := os.WriteFile(filepath.Join(dir, "go.mod"), []byte(goMod), 0o644); err != nil {
		t.Fatal(err)
	}
	block := regexp.MustCompile("(?ms)^```go\n(.*?)^```$")
	count := 0
	for _, readme := range []string{filepath.Join(root, "README.md"), "README.md"} {
		data, err := os.ReadFile(readme)
		if err != nil {
			t.Fatal(err)
		}
		blocks := block.FindAllStringSubmatch(string(data), -1)
		if len(blocks) == 0 {
			t.Errorf("%s has no Go example", readme)
		}
		for _, b := range blocks {
			source := b[1]
			if !strings.HasPrefix(source, "package ") {
				source = "package main\n\nimport (\n\t\"context\"\n\n\tggen \"github.com/shiwano/ggen/clients/go\"\n)\n\n" +
					"func run(ctx context.Context) error {\n" + source + "\treturn nil\n}\n\nfunc main() { _ = run }\n"
			}
			count++
			example := filepath.Join(dir, fmt.Sprintf("example%d", count))
			if err := os.MkdirAll(example, 0o755); err != nil {
				t.Fatal(err)
			}
			if err := os.WriteFile(filepath.Join(example, "main.go"), []byte(source), 0o644); err != nil {
				t.Fatal(err)
			}
		}
	}
	cmd := exec.Command("go", "build", "-o", os.DevNull, "./...")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off", "GOWORK=off")
	if out, err := cmd.CombinedOutput(); err != nil {
		t.Fatalf("%v\n%s", err, out)
	}
}
