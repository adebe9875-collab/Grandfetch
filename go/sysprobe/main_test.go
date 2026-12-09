package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestReadOSNotEmpty(t *testing.T) {
	if got := readOS(); strings.TrimSpace(got) == "" {
		t.Fatal("expected an OS name")
	}
}

func TestReadOSFallbackWhenFileMissing(t *testing.T) {
	path := filepath.Join(t.TempDir(), "missing-os-release")
	if got := readOSFrom(path); got != "Linux" {
		t.Fatalf("readOSFrom() = %q, want Linux", got)
	}
}

func TestReadOSParsesQuotedName(t *testing.T) {
	path := filepath.Join(t.TempDir(), "os-release")
	if err := os.WriteFile(path, []byte("NAME=Example\nPRETTY_NAME=\"Example Linux\"\n"), 0600); err != nil {
		t.Fatal(err)
	}
	if got := readOSFrom(path); got != "Example Linux" {
		t.Fatalf("readOSFrom() = %q, want Example Linux", got)
	}
}
