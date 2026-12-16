package ggen

import (
	"context"
	"fmt"
	"os"
	"testing"
)

// TestResolveTheReleasedBinary downloads the CPU binary of ServerVersion into $GGEN_RESOLVE_DIR and
// appends GGEN_BIN=<its path> to $GGEN_RESOLVE_ENV, for testing a release against it.
func TestResolveTheReleasedBinary(t *testing.T) {
	dir := os.Getenv("GGEN_RESOLVE_DIR")
	if dir == "" {
		t.Skip("GGEN_RESOLVE_DIR is not set")
	}
	res, err := resolveBinary(context.Background(), binaryOptions{binaryDir: dir, download: true}, "cpu")
	if err != nil {
		t.Fatal(err)
	}
	f, err := os.OpenFile(os.Getenv("GGEN_RESOLVE_ENV"), os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o644)
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	if _, err := fmt.Fprintf(f, "GGEN_BIN=%s\n", res.path); err != nil {
		t.Fatal(err)
	}
}
