// Optional system probe; the Rust binary remains the primary application.
package main

import (
	"bufio"
	"encoding/json"
	"fmt"
	"os"
	"runtime"
	"strings"
)

type Info struct {
	OS           string `json:"os"`
	Architecture string `json:"architecture"`
	Platform     string `json:"platform"`
	GoVersion    string `json:"go_version"`
	Hostname     string `json:"hostname"`
}

func readOSFrom(path string) string {
	file, err := os.Open(path)
	if err != nil {
		return "Linux"
	}
	defer file.Close()

	scanner := bufio.NewScanner(file)
	for scanner.Scan() {
		line := scanner.Text()
		if strings.HasPrefix(line, "PRETTY_NAME=") {
			value := strings.TrimPrefix(line, "PRETTY_NAME=")
			value = strings.Trim(value, "\"")
			return value
		}
	}
	return "Linux"
}

func readOS() string { return readOSFrom("/etc/os-release") }

func main() {
	host, _ := os.Hostname()
	info := Info{OS: readOS(), Architecture: runtime.GOARCH, Platform: runtime.GOOS, GoVersion: runtime.Version(), Hostname: host}
	encoder := json.NewEncoder(os.Stdout)
	encoder.SetIndent("", "  ")
	if err := encoder.Encode(info); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}
