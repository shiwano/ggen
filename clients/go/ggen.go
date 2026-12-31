//go:generate go run ./internal/generate

// Package ggen runs image, video and audio models with a `ggen session` child process, which it
// downloads on first use.
package ggen

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"unicode/utf8"
)

// GGen is a `ggen session` process. It lives until Close.
type GGen struct {
	session *session
	moves   *moves
}

// Option configures Open, Serve and Devices.
type Option func(*options)

type options struct {
	modelDirs    []string
	binaryDir    string
	keepBinaries bool
	backend      string
	device       *int
	download     bool
	engine       string
	hfToken      *string
	civitaiToken *string
	url          string
	apiKey       *string
	runpod       *Runpod
	onProvision  func(Provision)
	host         string
	port         int
	outputTTL    *int
	onDownload   func(DownloadProgress)
	releases     string
	set          []string
}

func (o *options) mark(name string) { o.set = append(o.set, name) }

// marked returns the names that options set, in the order of names.
func (o *options) marked(names ...string) []string {
	var set []string
	for _, name := range names {
		if slices.Contains(o.set, name) {
			set = append(set, name)
		}
	}
	return set
}

// WithModelDir passes each directory as --model-dir. The default is the binary's.
func WithModelDir(dirs ...string) Option {
	return func(o *options) { o.modelDirs = append(o.modelDirs, dirs...); o.mark("modelDir") }
}

// WithBinaryDir sets where the binaries are: they go to <dir>/<ServerVersion>. The default dir is
// ~/.cache/ggen/bin.
func WithBinaryDir(dir string) Option { return func(o *options) { o.binaryDir = dir } }

// WithPruneBinaries(false) keeps the other versions' directories in the binary dir after downloading
// a binary.
func WithPruneBinaries(prune bool) Option { return func(o *options) { o.keepBinaries = !prune } }

// WithBackend sets the backend: cpu, cuda, rocm, vulkan, metal, or auto, the default, which runs the
// first of cuda, rocm, vulkan and cpu that Devices lists, and Metal on macOS arm64.
func WithBackend(backend string) Option {
	return func(o *options) { o.backend = backend; o.mark("backend") }
}

// WithDevice sets the index of a device of the backend. The default is 0.
func WithDevice(index int) Option {
	return func(o *options) { o.device = &index; o.mark("device") }
}

// WithDownload(false) downloads neither the binary nor weights; with WithURL, only the binary.
func WithDownload(download bool) Option { return func(o *options) { o.download = download } }

// WithEngine sets the engine; "fake" runs jobs without an engine or weights.
func WithEngine(engine string) Option {
	return func(o *options) { o.engine = engine; o.mark("engine") }
}

// WithHFToken passes token to the process as HF_TOKEN.
func WithHFToken(token string) Option {
	return func(o *options) { o.hfToken = &token; o.mark("hfToken") }
}

// WithCivitaiToken passes token to the process as CIVITAI_TOKEN.
func WithCivitaiToken(token string) Option {
	return func(o *options) { o.civitaiToken = &token; o.mark("civitaiToken") }
}

// WithURL relays jobs to the `ggen serve` at url through the CPU binary, Metal's on macOS arm64.
func WithURL(url string) Option {
	return func(o *options) { o.url = url; o.mark("url") }
}

// WithAPIKey sets the API key of the server of WithURL, or the one Serve requires of every request.
// With WithRunpod, it is the GGEN_API_KEY of the Pod's server, by default a new Pod's random key, or
// a reused Pod's own.
func WithAPIKey(key string) Option {
	return func(o *options) { o.apiKey = &key; o.mark("apiKey") }
}

// Runpod is a Runpod Pod that runs `ggen serve`.
type Runpod struct {
	// GPU are the GPU IDs, such as "NVIDIA A40", tried in order until one can be placed.
	GPU []string
	// Name names the Pod ggen-<Name>, and a session of the same name reuses it. The default is a
	// random name.
	Name string
	// ContainerDisk is the GB of the Pod's container disk, which holds the weights. The default is 100.
	ContainerDisk *int
	// UnusedTimeout is the seconds the Pod stays once no session or job uses it, at least 60. The
	// default is 300. A reused Pod keeps the value it was created with.
	UnusedTimeout *int
	// APIKey is the Runpod API key. The default is the RUNPOD_API_KEY environment variable.
	APIKey string
}

// Provision is the progress of a Pod's start.
type Provision struct {
	// Name is the session's name, Runpod.Name.
	Name string `json:"name"`
	// Status is "creating" the Pod, "starting" its container, or "waiting" for its server.
	Status string `json:"status"`
	// ElapsedMs is the milliseconds since the session started.
	ElapsedMs int64 `json:"elapsedMs"`
}

// WithRunpod relays jobs to a `ggen serve` on a Runpod Pod that Open starts, through the CPU binary,
// Metal's on macOS arm64. WithHFToken and WithCivitaiToken pass their tokens to the Pod. Instances and
// StopInstances take only its APIKey.
func WithRunpod(runpod Runpod) Option {
	return func(o *options) { o.runpod = &runpod; o.mark("runpod") }
}

// WithProvision calls f with each progress of the Pod's start of WithRunpod, on the goroutine that
// calls Open, until the Pod's server answers.
func WithProvision(f func(Provision)) Option {
	return func(o *options) { o.onProvision = f; o.mark("onProvision") }
}

// WithDownloadProgress calls f while the binary downloads.
func WithDownloadProgress(f func(DownloadProgress)) Option {
	return func(o *options) { o.onDownload = f }
}

// WithOutputTTL sets the seconds a finished job and its unsaved outputs last. The default is 3600.
func WithOutputTTL(seconds int) Option {
	return func(o *options) { o.outputTTL = &seconds; o.mark("outputTtl") }
}

// WithHost sets the IP address Serve listens on, by default 127.0.0.1.
func WithHost(host string) Option {
	return func(o *options) { o.host = host; o.mark("host") }
}

// WithPort sets the port Serve listens on, by default 0, a free port.
func WithPort(port int) Option {
	return func(o *options) { o.port = port; o.mark("port") }
}

func withReleases(base string) Option { return func(o *options) { o.releases = base } }

func newOptions(opts []Option) *options {
	o := &options{download: true}
	for _, opt := range opts {
		opt(o)
	}
	return o
}

func (o *options) binary() binaryOptions {
	return binaryOptions{
		binaryDir:    o.binaryDir,
		keepBinaries: o.keepBinaries,
		download:     o.download,
		onDownload:   o.onDownload,
		releases:     o.releases,
	}
}

// Open downloads the binary unless it is there and starts a session. Cancelling ctx stops the start;
// with WithRunpod, it waits for the session to stop its Pod unless another session uses it.
func Open(ctx context.Context, opts ...Option) (*GGen, error) {
	o := newOptions(opts)
	if served := o.marked("host", "port"); len(served) > 0 {
		return nil, &Error{Code: CodeInputInvalid, Message: strings.Join(served, ", ") + ": only with Serve", Field: served[0]}
	}
	mode, where, misplaced := "local", "with url or runpod", o.marked("apiKey", "onProvision")
	switch {
	case o.runpod != nil:
		mode, where = "runpod", "without runpod"
		misplaced = o.marked("url", "modelDir", "backend", "device", "engine")
	case o.url != "":
		mode, where = "url", "without url"
		misplaced = o.marked("modelDir", "backend", "device", "hfToken", "civitaiToken", "engine", "onProvision")
	}
	if len(misplaced) > 0 {
		return nil, &Error{
			Code:    CodeInputInvalid,
			Message: strings.Join(misplaced, ", ") + ": only " + where,
			Field:   misplaced[0],
		}
	}
	if err := o.checkAPIKey(); err != nil {
		return nil, err
	}
	if mode == "runpod" {
		if err := checkRunpod(o.runpod); err != nil {
			return nil, err
		}
	}

	backend := o.backend
	if mode != "local" {
		p, err := platform()
		if err != nil {
			return nil, err
		}
		backend = relayBackend(p)
	}
	res, err := resolveBinary(ctx, o.binary(), backend)
	if err != nil {
		return nil, err
	}
	start := sessionStart{binary: res.path}
	switch mode {
	case "runpod":
		start.args, start.env = o.runpodArgs()
		start.onProvision = o.onProvision
		start.graceful = true
	case "url":
		start.args = []string{"--url", o.url}
		if o.apiKey != nil {
			start.env = append(start.env, apiKeyEnv+"="+*o.apiKey)
		}
	default:
		start.args, start.env = o.localArgs(res.backend)
	}
	if o.outputTTL != nil {
		start.args = append(start.args, "--output-ttl="+strconv.Itoa(*o.outputTTL))
	}
	s, err := startSession(ctx, start)
	if err != nil {
		return nil, err
	}
	return &GGen{session: s, moves: &moves{}}, nil
}

func (o *options) runpodArgs() (args, env []string) {
	r := o.runpod
	name := r.Name
	if name == "" {
		name = strings.ReplaceAll(newID(), "-", "")[:16]
	}
	args = append(args, "--runpod-name="+name)
	for _, gpu := range r.GPU {
		args = append(args, "--runpod-gpu="+gpu)
	}
	if r.ContainerDisk != nil {
		args = append(args, "--runpod-container-disk="+strconv.Itoa(*r.ContainerDisk))
	}
	if r.UnusedTimeout != nil {
		args = append(args, "--runpod-unused-timeout="+strconv.Itoa(*r.UnusedTimeout))
	}
	if r.APIKey != "" {
		env = append(env, runpodAPIKeyEnv+"="+r.APIKey)
	}
	if o.apiKey != nil {
		env = append(env, apiKeyEnv+"="+*o.apiKey)
	}
	if o.hfToken != nil {
		env = append(env, "HF_TOKEN="+*o.hfToken)
	}
	if o.civitaiToken != nil {
		env = append(env, "CIVITAI_TOKEN="+*o.civitaiToken)
	}
	return args, env
}

const runpodAPIKeyEnv = "RUNPOD_API_KEY"

var namePattern = regexp.MustCompile(`^[a-z0-9-]{1,32}$`)

func checkName(name, field string) error {
	if !namePattern.MatchString(name) {
		return &Error{Code: CodeInputInvalid, Message: field + ": expected 1 to 32 of a-z, 0-9 and -", Field: field}
	}
	return nil
}

func checkRunpod(r *Runpod) error {
	if len(r.GPU) == 0 || slices.Contains(r.GPU, "") {
		return &Error{Code: CodeInputInvalid, Message: "runpod.gpu: expected GPU IDs", Field: "runpod.gpu"}
	}
	if r.Name != "" {
		if err := checkName(r.Name, "runpod.name"); err != nil {
			return err
		}
	}
	for _, f := range []struct {
		name  string
		value *int
		least int
	}{{"containerDisk", r.ContainerDisk, 1}, {"unusedTimeout", r.UnusedTimeout, 60}} {
		if f.value != nil && *f.value < f.least {
			field := "runpod." + f.name
			return &Error{Code: CodeInputInvalid, Message: fmt.Sprintf("%s: expected an integer of at least %d", field, f.least), Field: field}
		}
	}
	return nil
}

// Instance is an instance that a session started on a GPU cloud, as `ggen instances list` gives it.
type Instance struct {
	// Provider is "runpod".
	Provider string `json:"provider"`
	// ID is the provider's ID of the instance.
	ID string `json:"id"`
	// Name is the session's name, such as Runpod.Name.
	Name      string `json:"name"`
	GPU       string `json:"gpu"`
	Status    string `json:"status"`
	CreatedAt string `json:"createdAt"`
	// URL is the URL of its server, for opening a session with WithURL.
	URL string `json:"url"`
	// Jobs is the number of queued and running jobs, or nil when its server does not answer.
	Jobs *int `json:"jobs"`
}

// Instances lists the instances that sessions started on GPU clouds, as `ggen instances list`. It
// takes WithBinaryDir, WithPruneBinaries, WithDownload, WithDownloadProgress, and the APIKey of
// WithRunpod.
func Instances(ctx context.Context, opts ...Option) ([]Instance, error) {
	return instancesCommand(ctx, []string{"list"}, opts)
}

// StopInstances stops the instances of names, every one when names is nil, that no session or job
// uses, or every one with force, as `ggen instances stop`, and returns those it stopped. It takes
// the options of Instances.
func StopInstances(ctx context.Context, names []string, force bool, opts ...Option) ([]Instance, error) {
	for _, name := range names {
		if err := checkName(name, "names"); err != nil {
			return nil, err
		}
	}
	args := []string{"stop"}
	if force {
		args = append(args, "--force")
	}
	return instancesCommand(ctx, append(append(args, "--"), names...), opts)
}

func instancesCommand(ctx context.Context, args []string, opts []Option) ([]Instance, error) {
	o := newOptions(opts)
	p, err := platform()
	if err != nil {
		return nil, err
	}
	res, err := resolveBinary(ctx, o.binary(), relayBackend(p))
	if err != nil {
		return nil, err
	}
	var env []string
	if o.runpod != nil && o.runpod.APIKey != "" {
		env = append(env, runpodAPIKeyEnv+"="+o.runpod.APIKey)
	}
	out, err := runCommand(ctx, res.path, append([]string{"instances"}, args...), childEnv(env))
	if err = settled(ctx, err); err != nil {
		var printed struct {
			Error *errorDetail `json:"error"`
		}
		var e *Error
		if errors.As(err, &e) && e.exited && json.Unmarshal(out, &printed) == nil && printed.Error != nil {
			failure := printed.Error.err()
			failure.Stderr = e.Stderr
			return nil, failure
		}
		return nil, err
	}
	instances := []Instance{}
	if err := json.Unmarshal(out, &instances); err != nil {
		return nil, errorf(CodeProcessExited, "ggen instances: %v", err)
	}
	return instances, nil
}

func (o *options) checkAPIKey() error {
	if o.apiKey != nil && *o.apiKey == "" {
		return &Error{Code: CodeInputInvalid, Message: "apiKey: empty", Field: "apiKey"}
	}
	return nil
}

// localArgs are the arguments and environment of a local session or server on backend.
func (o *options) localArgs(backend string) (args, env []string) {
	for _, dir := range o.modelDirs {
		args = append(args, "--model-dir", dir)
	}
	args = append(args, "--backend", backend)
	if o.device != nil {
		args = append(args, "--device", strconv.Itoa(*o.device))
	}
	if o.engine != "" {
		args = append(args, "--engine", o.engine)
	}
	if !o.download {
		args = append(args, "--offline")
	}
	if o.hfToken != nil {
		env = append(env, "HF_TOKEN="+*o.hfToken)
	}
	if o.civitaiToken != nil {
		env = append(env, "CIVITAI_TOKEN="+*o.civitaiToken)
	}
	return args, env
}

// Devices lists the devices of the backends this machine can run, as `ggen devices`. It takes
// WithBinaryDir, WithPruneBinaries, WithDownload and WithDownloadProgress.
func Devices(ctx context.Context, opts ...Option) ([]Device, error) {
	return listDevices(ctx, newOptions(opts).binary())
}

// BundleOptions is what to ship with an app: the binaries of a platform and the weights of models.
type BundleOptions struct {
	// Models are the kinds, each with the components that replace its defaults, whose weights go to
	// ModelDirs.
	Models []Model
	// Platform is the platform of the binaries: linux-x86_64, linux-arm64, windows-x86_64 or
	// darwin-arm64. The default is this machine's.
	Platform string
	// Backends are the backends whose binaries go to <BinaryDir>/<ServerVersion>, given with it.
	Backends  []string
	BinaryDir string
	// ModelDirs are passed as --model-dir. The default is the binary's, ~/.cache/ggen/models.
	ModelDirs []string
	// HFToken is passed to the process as HF_TOKEN.
	HFToken string
	// CivitaiToken is passed to the process as CIVITAI_TOKEN.
	CivitaiToken string
	// Verify computes the SHA-256 of each weight already in ModelDirs instead of trusting its record.
	Verify     bool
	OnProgress func(kind string, progress Progress)
}

// Bundle writes the binaries of Backends for Platform to <BinaryDir>/<ServerVersion> and the weights
// of Models to ModelDirs, with the CPU binary of this machine, Metal on macOS arm64. Cancelling ctx
// stops it with ctx's error.
func Bundle(ctx context.Context, o BundleOptions) error {
	p, err := platform()
	if err != nil {
		return err
	}
	return bundle(ctx, o, bundleRunner{backend: relayBackend(p)})
}

// bundleRunner is the binary that bundles, and the engine of its session.
type bundleRunner struct {
	binaryDir string
	backend   string
	releases  string
	engine    string
}

func bundle(ctx context.Context, o BundleOptions, runner bundleRunner) (err error) {
	if (o.BinaryDir == "") != (len(o.Backends) == 0) {
		field := "backends"
		if o.BinaryDir == "" {
			field = "binaryDir"
		}
		return &Error{Code: CodeInputInvalid, Message: "binaryDir, backends: only together", Field: field}
	}
	if err := ctx.Err(); err != nil {
		return err
	}
	if o.BinaryDir != "" {
		target := o.Platform
		if target == "" {
			if target, err = platform(); err != nil {
				return err
			}
		}
		if err := placeBinaries(ctx, runner, target, o.Backends, o.BinaryDir); err != nil {
			return err
		}
	}
	if len(o.Models) == 0 {
		return nil
	}
	opts := []Option{WithBinaryDir(runner.binaryDir), WithBackend(runner.backend), withReleases(runner.releases)}
	if runner.engine != "" {
		opts = append(opts, WithEngine(runner.engine))
	}
	if len(o.ModelDirs) > 0 {
		opts = append(opts, WithModelDir(o.ModelDirs...))
	}
	if o.HFToken != "" {
		opts = append(opts, WithHFToken(o.HFToken))
	}
	if o.CivitaiToken != "" {
		opts = append(opts, WithCivitaiToken(o.CivitaiToken))
	}
	g, err := Open(ctx, opts...)
	if err != nil {
		return err
	}
	defer g.Close()
	for _, model := range o.Models {
		var jobOpts []JobOption
		if o.OnProgress != nil {
			jobOpts = append(jobOpts, WithProgress(func(p Progress) { o.OnProgress(model.Kind, p) }))
		}
		if err := g.Fetch(ctx, FetchRequest{Kind: model.Kind, Components: model.Components, Verify: o.Verify}, jobOpts...); err != nil {
			return err
		}
	}
	return nil
}

// Backend is the backend the session runs.
func (g *GGen) Backend() string { return g.session.backend }

// PID is the process ID of `ggen session`.
func (g *GGen) PID() int { return g.session.pid() }

// Close cancels unfinished jobs, removes unsaved outputs and waits for the process to exit.
func (g *GGen) Close() error {
	g.session.close()
	return nil
}

// Progress is a job's status. QueuePosition is set while queued.
type Progress struct {
	Status        string
	QueuePosition *int
	// Fraction is the progress of Status from 0 to 1, or nil while unknown.
	Fraction *float64
}

// JobOption configures a job.
type JobOption func(*jobOptions)

type jobOptions struct {
	id         string
	onProgress func(Progress)
	onLog      func(LogRecord)
}

// WithJobID sets the job ID, a random UUID by default. Resubmitting the ID of a finished job returns its result.
func WithJobID(id string) JobOption { return func(o *jobOptions) { o.id = id } }

// WithProgress calls f with each progress of the job, on the goroutine that waits for it.
func WithProgress(f func(Progress)) JobOption { return func(o *jobOptions) { o.onProgress = f } }

// WithLog calls f with each line added to the job log, on the goroutine that waits for it.
func WithLog(f func(LogRecord)) JobOption { return func(o *jobOptions) { o.onLog = f } }

// Run runs a job and waits for it. Several may run at once from several goroutines. When ctx
// ends first, Run cancels the job and returns ctx's error at once; the job ID stays taken until
// the session ends the job.
func (g *GGen) Run[R any](ctx context.Context, req Request[R], opts ...JobOption) (R, error) {
	var zero R
	request, err := req.encode()
	if err != nil {
		return zero, errorf(CodeInputInvalid, "the request: %v", err)
	}
	request, err = absolutePaths(req.kind(), request)
	if err != nil {
		return zero, err
	}
	done, err := g.run(ctx, request, opts)
	if err != nil {
		return zero, err
	}
	result := &Result{Outputs: map[string]Output{}, Request: done.Request}
	for i := range done.Outputs {
		output, err := done.Outputs[i].toOutput(g.moves)
		if err != nil {
			return zero, err
		}
		result.Outputs[done.Outputs[i].Name] = output
	}
	return req.newResult(result)
}

// Fetch downloads the weights req.Kind loads without running the model, and waits for it.
func (g *GGen) Fetch(ctx context.Context, req FetchRequest, opts ...JobOption) error {
	request, err := withKind("fetch", struct {
		Model  FetchRequest `json:"model"`
		Verify bool         `json:"verify,omitempty"`
	}{req, req.Verify})
	if err != nil {
		return errorf(CodeInputInvalid, "the request: %v", err)
	}
	_, err = g.run(ctx, request, opts)
	return err
}

func (g *GGen) run(ctx context.Context, request json.RawMessage, opts []JobOption) (*event, error) {
	o := &jobOptions{}
	for _, opt := range opts {
		opt(o)
	}
	if o.id == "" {
		o.id = newID()
	} else if !utf8.ValidString(o.id) {
		return nil, &Error{Code: CodeInputInvalid, Message: "id: not UTF-8", Field: "id"}
	}
	if err := ctx.Err(); err != nil {
		return nil, err
	}
	j, err := g.session.submit(o.id, request)
	if err != nil {
		return nil, err
	}
	ended := false
	defer func() {
		if !ended {
			g.session.cancel(j)
		}
	}()
	for {
		select {
		case <-j.wake:
		case <-ctx.Done():
			return nil, ctx.Err()
		}
		events, end := j.take()
		for _, e := range events {
			switch e.Type {
			case "status":
				if o.onProgress != nil {
					o.onProgress(Progress{Status: e.Status, QueuePosition: e.QueuePosition, Fraction: e.Fraction})
				}
			case "log":
				if o.onLog != nil && e.Record != nil {
					o.onLog(*e.Record)
				}
			}
		}
		if end == nil {
			continue
		}
		ended = true
		switch {
		case end.succeeded != nil:
			return end.succeeded, nil
		case end.cancelled:
			return nil, errorf(CodeCancelled, "job %s was cancelled", j.id)
		}
		return nil, end.err
	}
}

// Health returns the backend, the device that runs jobs, the devices with their free memory, and the
// loaded model.
func (g *GGen) Health(ctx context.Context) (*Health, error) {
	return g.session.health(ctx)
}
