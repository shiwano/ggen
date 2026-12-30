package ggen

import (
	"archive/zip"
	"bytes"
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"slices"
	"strings"
	"time"
	"unicode/utf8"
)

const (
	releasesURL   = "https://github.com/shiwano/ggen/releases/download"
	manifestName  = "manifest.json"
	archiveDigest = ".archive-sha256"
	redirects     = 5
)

var (
	autoOrder   = []string{"cuda", "rocm", "vulkan", "cpu"}
	backends    = []string{"cpu", "cuda", "rocm", "vulkan", "metal"}
	hexDigest   = regexp.MustCompile(`^[0-9a-fA-F]{64}$`)
	versionName = regexp.MustCompile(`^[0-9]+\.[0-9]+\.[0-9]+(?:[-+][0-9A-Za-z.+-]+)?$`)
	httpURL     = regexp.MustCompile(`^https?://`)
)

// Device is a device of a backend, as `ggen devices` lists it.
type Device struct {
	Backend string `json:"backend"`
	Index   int    `json:"index"`
	Name    string `json:"name"`
	// MemoryTotal is in bytes.
	MemoryTotal int64 `json:"memoryTotal"`
}

// DownloadProgress is the progress of downloading the binary of Backend, in bytes.
type DownloadProgress struct {
	Backend   string
	Completed int64
	Total     int64
}

type manifest struct {
	Version  string           `json:"version"`
	Archives map[string]entry `json:"archives"`
	Probes   map[string]entry `json:"probes"`
}

type entry struct {
	URL    string  `json:"url"`
	SHA256 string  `json:"sha256"`
	Size   float64 `json:"size"`
}

type resolved struct {
	path    string
	backend string
}

type binaryOptions struct {
	binaryDir    string
	keepBinaries bool
	download     bool
	onDownload   func(DownloadProgress)
	releases     string
}

func platform() (string, error) {
	os := map[string]string{"linux": "linux", "darwin": "darwin", "windows": "windows"}[runtime.GOOS]
	arch := map[string]string{"amd64": "x86_64", "arm64": "arm64"}[runtime.GOARCH]
	if os == "" || arch == "" {
		return "", errorf(CodeBinaryUnavailable, "unsupported platform %s-%s", runtime.GOOS, runtime.GOARCH)
	}
	return os + "-" + arch, nil
}

func isWindows() bool { return runtime.GOOS == "windows" }

// relayBackend is the platform's lightest binary, for a session that runs no engine.
func relayBackend(platform string) string {
	if platform == "darwin-arm64" {
		return "metal"
	}
	return "cpu"
}

func defaultBinaryDir() (string, error) {
	if dir := os.Getenv("GGEN_BINARY_DIR"); dir != "" {
		return dir, nil
	}
	base := os.Getenv("XDG_CACHE_HOME")
	if base == "" {
		home, err := os.UserHomeDir()
		if err != nil {
			return "", errorf(CodeBinaryUnavailable, "no home directory for the default binaryDir: %v", err)
		}
		base = filepath.Join(home, ".cache")
	}
	return filepath.Join(base, "ggen", "bin"), nil
}

// pruneVersions removes the directories of the other versions in binaryDir, ignoring a failure to
// remove one.
func pruneVersions(binaryDir, version string) {
	entries, _ := os.ReadDir(binaryDir)
	for _, e := range entries {
		if e.IsDir() && e.Name() != version && versionName.MatchString(e.Name()) {
			_ = os.RemoveAll(filepath.Join(binaryDir, e.Name()))
		}
	}
}

const abandoned = time.Hour

// removeAbandoned removes the temporary directories of downloads to dir that wrote nothing for an hour,
// ignoring a failure.
func removeAbandoned(dir, platform string) {
	entries, _ := os.ReadDir(dir)
	for _, e := range entries {
		if !e.IsDir() || !strings.HasPrefix(e.Name(), "."+platform+"-") {
			continue
		}
		path := filepath.Join(dir, e.Name())
		info, err := os.Stat(path)
		if err != nil {
			continue
		}
		last := info.ModTime()
		if archive, err := os.Stat(filepath.Join(path, "archive.zip")); err == nil && archive.ModTime().After(last) {
			last = archive.ModTime()
		}
		if time.Since(last) > abandoned {
			_ = os.RemoveAll(path)
		}
	}
}

func executable(binaryDir, platform, backend string) string {
	name := "ggen"
	if isWindows() {
		name = "ggen.exe"
	}
	return filepath.Join(binaryDir, platform+"-"+backend, "bin", name)
}

func exists(path string) bool {
	_, err := os.Stat(path)
	return err == nil
}

// ioUnavailable turns a failure to read or write binaryDir into CodeBinaryUnavailable.
func ioUnavailable(binaryDir string, err error) error {
	var e *Error
	if err == nil || errors.As(err, &e) || errors.Is(err, context.Canceled) || errors.Is(err, context.DeadlineExceeded) {
		return err
	}
	return errorf(CodeBinaryUnavailable, "%s: %v", binaryDir, err)
}

func parseManifest(text []byte, origin string) (*manifest, error) {
	if !utf8.Valid(text) {
		return nil, fmt.Errorf("%s: not UTF-8", origin)
	}
	var shape struct {
		Version  *string                    `json:"version"`
		Archives map[string]json.RawMessage `json:"archives"`
		Probes   map[string]json.RawMessage `json:"probes"`
	}
	if err := json.Unmarshal(text, &shape); err != nil {
		return nil, fmt.Errorf("%s: %v", origin, err)
	}
	if shape.Version == nil || shape.Archives == nil {
		return nil, fmt.Errorf("%s: not a manifest", origin)
	}
	m := &manifest{Version: *shape.Version, Archives: map[string]entry{}, Probes: map[string]entry{}}
	check := func(into map[string]entry, raw map[string]json.RawMessage) error {
		for key, data := range raw {
			var e struct {
				URL    *string  `json:"url"`
				SHA256 *string  `json:"sha256"`
				Size   *float64 `json:"size"`
			}
			if json.Unmarshal(data, &e) != nil || e.URL == nil || e.SHA256 == nil || e.Size == nil ||
				!hexDigest.MatchString(*e.SHA256) || *e.Size <= 0 || !httpURL.MatchString(*e.URL) {
				return fmt.Errorf("%s: invalid entry %s", origin, key)
			}
			into[key] = entry{URL: *e.URL, SHA256: *e.SHA256, Size: *e.Size}
		}
		return nil
	}
	if err := check(m.Archives, shape.Archives); err != nil {
		return nil, err
	}
	if err := check(m.Probes, shape.Probes); err != nil {
		return nil, err
	}
	return m, nil
}

func readable(text []byte) bool {
	_, err := parseManifest(text, manifestName)
	return err == nil
}

// savedManifest is <binaryDir>/manifest.json, or nil when it is absent or unreadable; one of another
// version is refused.
func savedManifest(binaryDir, version string) (*manifest, error) {
	path := filepath.Join(binaryDir, manifestName)
	text, err := os.ReadFile(path)
	if err != nil || !readable(text) {
		return nil, nil
	}
	m, err := parseManifest(text, path)
	if err != nil {
		return nil, err
	}
	if m.Version != version {
		return nil, errorf(CodeBinaryUnavailable,
			"%s holds the binaries of ggen %s, not %s; use another binaryDir", binaryDir, m.Version, version)
	}
	return m, nil
}

// releaseManifest is the manifest of the release of version, saved as <binaryDir>/manifest.json when
// none is there.
func releaseManifest(ctx context.Context, binaryDir, version, releases string) (*manifest, error) {
	url := releases + "/v" + version + "/" + manifestName
	var text []byte
	err := httpGet(ctx, url, func(body io.Reader) (err error) {
		text, err = io.ReadAll(body)
		return err
	})
	var m *manifest
	if err == nil {
		m, err = parseManifest(text, url)
	}
	if err == nil && m.Version != version {
		err = fmt.Errorf("version %s, expected %s", m.Version, version)
	}
	if err != nil {
		return nil, errorf(CodeBinaryUnavailable, "%s: %v", url, err)
	}
	if err := saveManifest(binaryDir, text); err != nil {
		return nil, err
	}
	if _, err := savedManifest(binaryDir, version); err != nil {
		return nil, err
	}
	return m, nil
}

// saveManifest writes text as <binaryDir>/manifest.json unless a readable one is there.
func saveManifest(binaryDir string, text []byte) error {
	path := filepath.Join(binaryDir, manifestName)
	if current, err := os.ReadFile(path); err == nil && readable(current) {
		return nil
	}
	if err := os.MkdirAll(binaryDir, 0o755); err != nil {
		return err
	}
	temp := filepath.Join(binaryDir, "."+manifestName+"."+newID())
	if err := os.WriteFile(temp, text, 0o644); err != nil {
		return err
	}
	if err := os.Rename(temp, path); err != nil {
		_ = os.Remove(temp)
		return err
	}
	return nil
}

func checkVersion(ctx context.Context, binary, version string) error {
	out, err := runArgs(ctx, binary, []string{"--version"})
	if err != nil {
		return err
	}
	fields := strings.Fields(string(out))
	actual := ""
	if len(fields) > 0 {
		actual = fields[len(fields)-1]
	}
	if actual != version {
		return errorf(CodeBinaryUnavailable, "%s is ggen %s, not %s; use another binaryDir", binary, actual, version)
	}
	return nil
}

// placeBinaries runs `ggen bundle` with the binary runner resolves and the release manifest of
// ServerVersion.
func placeBinaries(ctx context.Context, runner bundleRunner, platform string, backends []string, binaryDir string) error {
	releases := runner.releases
	if releases == "" {
		releases = releasesURL
	}
	res, err := resolveBinary(ctx, binaryOptions{binaryDir: runner.binaryDir, download: true, releases: runner.releases}, runner.backend)
	if err != nil {
		return err
	}
	args := []string{"bundle", "--binary-dir", binaryDir, "--platform", platform}
	for _, backend := range backends {
		args = append(args, "--backend", backend)
	}
	args = append(args, "--manifest", releases+"/v"+ServerVersion+"/"+manifestName)
	_, err = runArgs(ctx, res.path, args)
	if err = settled(ctx, err); err != nil {
		var e *Error
		if errors.As(err, &e) && e.exited {
			message := e.Message
			if tail := strings.TrimSpace(e.Stderr); tail != "" {
				lines := strings.Split(tail, "\n")
				message = strings.TrimPrefix(strings.TrimSpace(lines[len(lines)-1]), "Error: ")
			}
			return &Error{Code: CodeBinaryUnavailable, Message: message, Stderr: e.Stderr}
		}
		return err
	}
	return nil
}

func runArgs(ctx context.Context, binary string, args []string) ([]byte, error) {
	return runCommand(ctx, binary, args, nil)
}

// runCommand runs binary with env, the caller's environment when nil. A failure returns stdout too.
func runCommand(ctx context.Context, binary string, args, env []string) ([]byte, error) {
	command := strings.Join(append([]string{binary}, args...), " ")
	cmd := exec.CommandContext(ctx, binary, args...)
	cmd.Env = env
	var stdout, stderr bytes.Buffer
	cmd.Stdout = &stdout
	cmd.Stderr = &stderr
	if err := cmd.Run(); err != nil {
		var exit *exec.ExitError
		if !errors.As(err, &exit) {
			return nil, errorf(CodeProcessExited, "%s: %v", command, err)
		}
		tail := stderr.Bytes()
		if len(tail) > 8192 {
			tail = tail[len(tail)-8192:]
		}
		e := errorf(CodeProcessExited, "%s exited with %d", command, exit.ExitCode())
		e.Stderr = string(tail)
		e.exited = true
		return stdout.Bytes(), e
	}
	return stdout.Bytes(), nil
}

func devices(ctx context.Context, binary string) ([]Device, error) {
	out, err := runArgs(ctx, binary, []string{"devices"})
	if err != nil {
		return nil, err
	}
	return parseDevices(out)
}

func probeDevices(ctx context.Context, probe string) ([]Device, error) {
	out, err := runArgs(ctx, probe, nil)
	if err != nil {
		return nil, err
	}
	return parseDevices(out)
}

func parseDevices(text []byte) ([]Device, error) {
	var listed struct {
		Devices []Device `json:"devices"`
	}
	if err := json.Unmarshal(text, &listed); err != nil {
		return nil, err
	}
	if listed.Devices == nil {
		return nil, errors.New("no devices in the output")
	}
	return listed.Devices, nil
}

func probePath(binaryDir, platform string, e entry) string {
	name := strings.ToLower(e.SHA256)
	if isWindows() {
		name += ".exe"
	}
	return filepath.Join(binaryDir, platform+"-probe", name)
}

// ensureProbe downloads ggen-probe unless it is there.
func ensureProbe(ctx context.Context, binaryDir, platform string, e entry) (string, error) {
	path := probePath(binaryDir, platform, e)
	if exists(path) {
		return path, nil
	}
	dir := filepath.Dir(path)
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return "", err
	}
	temp := filepath.Join(dir, "."+newID())
	defer os.Remove(temp)
	if err := unavailable(e, fetchArchive(ctx, e, temp, nil)); err != nil {
		return "", err
	}
	if !isWindows() {
		if err := os.Chmod(temp, 0o755); err != nil {
			return "", err
		}
	}
	if err := os.Rename(temp, path); err != nil && !exists(path) {
		return "", err
	}
	return path, nil
}

func install(ctx context.Context, source *manifest, binaryDir, platform, backend string, onDownload func(DownloadProgress)) error {
	key := platform + "-" + backend
	e, ok := source.Archives[key]
	if !ok {
		return errorf(CodeBinaryUnavailable, "no archive for %s in the manifest of %s", key, source.Version)
	}
	dest := filepath.Join(binaryDir, key)
	if err := os.MkdirAll(binaryDir, 0o755); err != nil {
		return err
	}
	temp, err := os.MkdirTemp(binaryDir, "."+key+"-")
	if err != nil {
		return err
	}
	defer os.RemoveAll(temp)
	archive := filepath.Join(temp, "archive.zip")
	err = fetchArchive(ctx, e, archive, func(completed int64) {
		if onDownload != nil {
			onDownload(DownloadProgress{Backend: backend, Completed: completed, Total: int64(e.Size)})
		}
	})
	if err == nil {
		err = extract(archive, filepath.Join(temp, key))
	}
	if err := unavailable(e, err); err != nil {
		return err
	}
	if !exists(executable(temp, platform, backend)) {
		return errorf(CodeBinaryUnavailable, "%s: no ggen executable in the archive", e.URL)
	}
	if !isWindows() {
		if err := os.Chmod(executable(temp, platform, backend), 0o755); err != nil {
			return err
		}
	}
	if err := os.WriteFile(filepath.Join(temp, key, archiveDigest), []byte(e.SHA256+"\n"), 0o644); err != nil {
		return err
	}
	if err := os.Rename(filepath.Join(temp, key), dest); err != nil {
		if !exists(executable(binaryDir, platform, backend)) {
			return errorf(CodeBinaryUnavailable, "%s exists without the ggen executable; remove it (%v)", dest, err)
		}
		recorded, _ := os.ReadFile(filepath.Join(dest, archiveDigest))
		if !strings.EqualFold(strings.TrimSpace(string(recorded)), e.SHA256) {
			return errorf(CodeBinaryUnavailable, "%s holds another archive than %s; remove it", dest, e.URL)
		}
	}
	return nil
}

func unavailable(e entry, err error) error {
	if err == nil {
		return nil
	}
	if _, ok := errors.AsType[*Error](err); ok {
		return err
	}
	return errorf(CodeBinaryUnavailable, "%s: %v", e.URL, err)
}

const downloadInterval = 250 * time.Millisecond

func fetchArchive(ctx context.Context, e entry, path string, progress func(int64)) error {
	file, err := os.Create(path)
	if err != nil {
		return err
	}
	digest := sha256.New()
	var completed int64
	var reported time.Time
	var reportedBytes int64
	err = httpGet(ctx, e.URL, func(body io.Reader) error {
		buf := make([]byte, 64<<10)
		for {
			n, err := body.Read(buf)
			if n > 0 {
				digest.Write(buf[:n])
				if _, err := file.Write(buf[:n]); err != nil {
					return err
				}
				completed += int64(n)
				if progress != nil && time.Since(reported) >= downloadInterval {
					reported = time.Now()
					reportedBytes = completed
					progress(completed)
				}
			}
			if err == io.EOF {
				if progress != nil && reportedBytes != completed {
					progress(completed)
				}
				return nil
			}
			if err != nil {
				return err
			}
		}
	})
	if closeErr := file.Close(); err == nil {
		err = closeErr
	}
	if err != nil {
		return err
	}
	if actual := hex.EncodeToString(digest.Sum(nil)); actual != strings.ToLower(e.SHA256) {
		return errorf(CodeBinaryUnavailable, "%s: SHA-256 %s does not match %s", e.URL, actual, e.SHA256)
	}
	return nil
}

var httpClient = &http.Client{
	Transport: &http.Transport{
		Proxy:                 http.ProxyFromEnvironment,
		DialContext:           (&net.Dialer{Timeout: 30 * time.Second}).DialContext,
		TLSHandshakeTimeout:   30 * time.Second,
		ResponseHeaderTimeout: 60 * time.Second,
	},
	CheckRedirect: func(_ *http.Request, via []*http.Request) error {
		if len(via) > redirects {
			return errors.New("too many redirects")
		}
		return nil
	},
}

// bodyIdleTimeout is how long a read of a response body may wait for data.
var bodyIdleTimeout = 60 * time.Second

// httpGet passes the body of a successful GET to read, following redirects.
func httpGet(ctx context.Context, url string, read func(io.Reader) error) error {
	bodyCtx, cancel := context.WithCancelCause(ctx)
	defer cancel(nil)
	req, err := http.NewRequestWithContext(bodyCtx, http.MethodGet, url, nil)
	if err != nil {
		return err
	}
	res, err := httpClient.Do(req)
	if err != nil {
		var urlErr interface{ Unwrap() error }
		if errors.As(err, &urlErr) && urlErr.Unwrap() != nil {
			return urlErr.Unwrap()
		}
		return err
	}
	defer res.Body.Close()
	if res.StatusCode < 200 || res.StatusCode > 299 {
		return fmt.Errorf("HTTP %d", res.StatusCode)
	}
	idle := fmt.Errorf("no data for %s", bodyIdleTimeout)
	timer := time.AfterFunc(bodyIdleTimeout, func() { cancel(idle) })
	timer.Stop()
	err = read(&idleReader{res.Body, timer})
	if ctx.Err() == nil && context.Cause(bodyCtx) == idle {
		return idle
	}
	return err
}

// idleReader runs timer during each read.
type idleReader struct {
	r     io.Reader
	timer *time.Timer
}

func (r *idleReader) Read(p []byte) (int, error) {
	r.timer.Reset(bodyIdleTimeout)
	defer r.timer.Stop()
	return r.r.Read(p)
}

func extract(archive, dest string) error {
	r, err := zip.OpenReader(archive)
	if err != nil {
		return fmt.Errorf("%s: %v", archive, err)
	}
	defer r.Close()
	for _, f := range r.File {
		parts := strings.Split(f.Name, "/")
		if strings.Contains(f.Name, `\`) || strings.HasPrefix(f.Name, "/") ||
			slices.ContainsFunc(parts, func(p string) bool { return p == ".." || strings.Contains(p, ":") }) {
			return fmt.Errorf("%s: unsafe entry %s", archive, f.Name)
		}
		target := filepath.Join(append([]string{dest}, parts...)...)
		if strings.HasSuffix(f.Name, "/") {
			if err := os.MkdirAll(target, 0o755); err != nil {
				return err
			}
			continue
		}
		if err := os.MkdirAll(filepath.Dir(target), 0o755); err != nil {
			return err
		}
		if err := extractFile(f, target); err != nil {
			return fmt.Errorf("%s: %s: %v", archive, f.Name, err)
		}
	}
	return nil
}

func extractFile(f *zip.File, target string) error {
	in, err := f.Open()
	if err != nil {
		return err
	}
	defer in.Close()
	mode := f.Mode().Perm()
	if mode == 0 || isWindows() {
		mode = 0o644
	}
	out, err := os.OpenFile(target, os.O_WRONLY|os.O_CREATE|os.O_TRUNC, mode)
	if err != nil {
		return err
	}
	if _, err := io.Copy(out, in); err != nil {
		out.Close()
		return err
	}
	if err := out.Close(); err != nil {
		return err
	}
	if !isWindows() {
		return os.Chmod(target, mode)
	}
	return nil
}
