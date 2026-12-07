package ggen

import (
	"context"
	"fmt"
	"os"
	"testing"
)

// TestResolveTheReleasedBinary downloads the CPU binary of ServerVersion into $GGEN_RESOLVE_DIR and
// prints GGEN_BIN=<its path>, for testing a release against it.
func TestResolveTheReleasedBinary(t *testing.T) {
	dir := os.Getenv("GGEN_RESOLVE_DIR")
	if dir == "" {
		t.Skip("GGEN_RESOLVE_DIR is not set")
	}
	res, err := resolveBinary(context.Background(), binaryOptions{binaryDir: dir, download: true}, "cpu")
	if err != nil {
		t.Fatal(err)
	}
	fmt.Println("GGEN_BIN=" + res.path)
}
