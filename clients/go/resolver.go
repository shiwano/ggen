package ggen

import (
	"context"
	"fmt"
	"maps"
	"os"
	"path/filepath"
	"slices"
	"strings"
)

// resolver chooses the backend and makes its binary ready, for one call.
type resolver struct {
	binaryOptions
	version  string
	platform string
	merged   *manifest
	dir      string
}

func newResolver(o binaryOptions) (*resolver, error) {
	p, err := platform()
	if err != nil {
		return nil, err
	}
	r := &resolver{binaryOptions: o, version: ServerVersion, platform: p}
	if r.binaryDir == "" {
		if r.binaryDir, err = defaultBinaryDir(); err != nil {
			return nil, err
		}
	}
	r.dir = filepath.Join(r.binaryDir, r.version)
	if r.releases == "" {
		r.releases = releasesURL
	}
	return r, nil
}

// resolveBinary returns the ggen executable of backend, "" for auto, downloading it unless download is off.
func resolveBinary(ctx context.Context, o binaryOptions, backend string) (resolved, error) {
	r, err := newResolver(o)
	if err != nil {
		return resolved{}, err
	}
	res, err := r.choose(ctx, backend)
	return res, settled(ctx, ioUnavailable(r.dir, err))
}

// settled is ctx's error in place of a failure while ctx ended.
func settled(ctx context.Context, err error) error {
	if err != nil && ctx.Err() != nil {
		return ctx.Err()
	}
	return err
}

func (r *resolver) choose(ctx context.Context, backend string) (resolved, error) {
	if r.download {
		removeAbandoned(r.dir, r.platform)
	}
	if backend == "" || backend == "auto" {
		chosen, missing, err := r.detect(ctx, false)
		if err != nil {
			if !r.download {
				return resolved{}, err
			}
			if chosen, missing, err = r.detect(ctx, true); err != nil {
				return resolved{}, err
			}
		}
		if missing {
			if _, err := r.mergedManifest(ctx); err != nil {
				return resolved{}, err
			}
			if chosen, _, err = r.detect(ctx, true); err != nil {
				return resolved{}, err
			}
		}
		backend = chosen
	} else if !slices.Contains(backends, backend) {
		return resolved{}, &Error{
			Code:    CodeInputInvalid,
			Message: "backend: one of auto, " + strings.Join(backends, ", "),
			Field:   "backend",
		}
	}
	path, err := r.ensure(ctx, backend)
	if err != nil {
		return resolved{}, err
	}
	return resolved{path: path, backend: backend}, nil
}

func (r *resolver) known() (*manifest, error) { return savedManifest(r.dir, r.version) }

func (r *resolver) mergedManifest(ctx context.Context) (*manifest, error) {
	if r.merged != nil {
		return r.merged, nil
	}
	release, err := releaseManifest(ctx, r.dir, r.version, r.releases)
	var saved *manifest
	if err == nil {
		saved, err = r.known()
	}
	if err != nil {
		return nil, err
	}
	m := &manifest{Version: r.version, Archives: map[string]entry{}, Probes: map[string]entry{}}
	for _, source := range []*manifest{release, saved} {
		if source == nil {
			continue
		}
		maps.Copy(m.Archives, source.Archives)
		maps.Copy(m.Probes, source.Probes)
	}
	r.merged = m
	return m, nil
}

func (r *resolver) ensure(ctx context.Context, backend string) (string, error) {
	path := executable(r.dir, r.platform, backend)
	key := r.platform + "-" + backend
	if exists(path) {
		known, err := r.known()
		if err != nil {
			return "", err
		}
		var expected string
		if known != nil {
			expected = known.Archives[key].SHA256
		}
		recorded, readErr := os.ReadFile(filepath.Join(r.dir, key, archiveDigest))
		switch {
		case expected == "" || readErr != nil:
			if err := checkVersion(ctx, path, r.version); err != nil {
				return "", err
			}
		case !strings.EqualFold(strings.TrimSpace(string(recorded)), expected):
			return "", errorf(CodeBinaryUnavailable,
				"%s holds another archive than the manifest of %s; remove it", filepath.Join(r.dir, key), r.version)
		}
		return path, nil
	}
	if !r.download {
		return "", errorf(CodeBinaryUnavailable, "%s not found and download is false", path)
	}
	source, err := r.known()
	if err != nil {
		return "", err
	}
	if source == nil {
		source = &manifest{}
	}
	if _, ok := source.Archives[key]; !ok {
		if source, err = r.mergedManifest(ctx); err != nil {
			return "", err
		}
	}
	if err := install(ctx, source, r.dir, r.platform, backend, r.onDownload); err != nil {
		return "", err
	}
	if !r.keepBinaries {
		pruneVersions(r.binaryDir, r.version)
	}
	return path, nil
}

func (r *resolver) installed() []string {
	return slices.DeleteFunc(slices.Clone(backends), func(b string) bool {
		return !exists(executable(r.dir, r.platform, b))
	})
}

// lister lists the devices with the executable that path makes ready.
type lister struct {
	name string
	path func() (string, error)
	list func(context.Context, string) ([]Device, error)
}

func (r *resolver) backendLister(ctx context.Context, backend string) lister {
	return lister{backend, func() (string, error) { return r.ensure(ctx, backend) }, devices}
}

// resolvedLister resolves backend for itself, with options o.
func resolvedLister(ctx context.Context, o binaryOptions, backend string) lister {
	return lister{backend, func() (string, error) {
		res, err := resolveBinary(ctx, o, backend)
		return res.path, err
	}, devices}
}

func (r *resolver) probeLister(ctx context.Context, probe entry) lister {
	return lister{"ggen-probe", func() (string, error) { return ensureProbe(ctx, r.dir, r.platform, probe) }, probeDevices}
}

type listerFailure struct {
	name string
	err  error
}

// firstDevices returns the name of the first lister that works, "" for none, with its devices, and
// adds those that fail before it to failures.
func firstDevices(ctx context.Context, listers []lister, failures *[]listerFailure) (string, []Device) {
	for _, l := range listers {
		path, err := l.path()
		var listed []Device
		if err == nil {
			listed, err = l.list(ctx, path)
		}
		if err == nil {
			return l.name, listed
		}
		*failures = append(*failures, listerFailure{l.name, err})
		if ctx.Err() != nil {
			break
		}
	}
	return "", nil
}

func describe(failures []listerFailure) string {
	parts := make([]string, len(failures))
	for i, f := range failures {
		parts[i] = f.name + ": " + messageOf(f.err)
	}
	return strings.Join(parts, "; ")
}

func lists(listed []Device, backend string) bool {
	return slices.ContainsFunc(listed, func(d Device) bool { return d.Backend == backend })
}

// source is the manifest that detect goes by.
type source struct {
	*manifest
	// consulted is whether the release was asked for it.
	consulted bool
	// unreachable is why the release did not give it.
	unreachable string
}

func (r *resolver) source(ctx context.Context, installed []string, remote bool) (source, error) {
	s := source{manifest: &manifest{}}
	if !r.download {
		return s, nil
	}
	local, err := r.known()
	if err != nil {
		return s, err
	}
	if !remote && local != nil {
		s.manifest = local
	} else if remote || !slices.ContainsFunc(autoOrder, func(b string) bool { return slices.Contains(installed, b) }) {
		s.consulted = true
		if merged, err := r.mergedManifest(ctx); err != nil {
			s.unreachable = fmt.Sprintf(" (%s)", messageOf(err))
		} else {
			s.manifest = merged
		}
	}
	return s, nil
}

// candidates are the backends auto can choose, the best first: those installed or in the manifest.
func (r *resolver) candidates(installed []string, s source) ([]string, error) {
	var candidates []string
	for _, b := range autoOrder {
		if slices.Contains(installed, b) || r.archived(s, b) {
			candidates = append(candidates, b)
		}
	}
	if len(candidates) == 0 {
		where := r.dir
		if r.download {
			where += " or the manifest of " + r.version
		}
		return nil, errorf(CodeBinaryUnavailable, "no ggen binary for %s in %s%s", r.platform, where, s.unreachable)
	}
	return candidates, nil
}

func (r *resolver) archived(s source, backend string) bool {
	_, ok := s.Archives[r.platform+"-"+backend]
	return ok
}

// listers are cpu's, those of the other installed backends, then the probe in place of the backends to
// download, or theirs when there is no probe.
func (r *resolver) listers(ctx context.Context, candidates, installed []string, s source) []lister {
	rank := func(b string) int {
		switch {
		case b == "cpu":
			return 0
		case slices.Contains(installed, b):
			return 1
		}
		return 2
	}
	order := slices.Clone(candidates)
	slices.SortStableFunc(order, func(a, b string) int { return rank(a) - rank(b) })
	probe, hasProbe := s.Probes[r.platform]
	listers := make([]lister, 0, len(order)+1)
	absent := false
	for _, b := range order {
		if slices.Contains(installed, b) || !hasProbe {
			listers = append(listers, r.backendLister(ctx, b))
		} else {
			absent = true
		}
	}
	if absent {
		listers = append(listers, r.probeLister(ctx, probe))
	}
	return listers
}

// detect returns the backend auto chooses, and whether a better one may be missing from the saved manifest.
func (r *resolver) detect(ctx context.Context, remote bool) (string, bool, error) {
	if r.platform == "darwin-arm64" {
		return "metal", false, nil
	}
	installed := r.installed()
	source, err := r.source(ctx, installed, remote)
	if err != nil {
		return "", false, err
	}
	candidates, err := r.candidates(installed, source)
	if err != nil {
		return "", false, err
	}
	if (source.consulted || !r.download) && slices.Equal(candidates, []string{"cpu"}) {
		return "cpu", false, nil
	}
	var failures []listerFailure
	name, listed := firstDevices(ctx, r.listers(ctx, candidates, installed, source), &failures)
	if name == "" && ctx.Err() != nil {
		return "", false, ctx.Err()
	}
	if i := slices.IndexFunc(candidates, func(b string) bool { return lists(listed, b) }); i >= 0 {
		chosen := candidates[i]
		better := autoOrder[:slices.Index(autoOrder, chosen)]
		missing := r.download && !source.consulted && slices.ContainsFunc(better, func(b string) bool {
			return lists(listed, b) && !slices.Contains(candidates, b)
		})
		return chosen, missing, nil
	}
	if name != "" {
		failures = append(failures, listerFailure{name, fmt.Errorf("none of %s has a device", strings.Join(candidates, ", "))})
	}
	return "", false, errorf(CodeBinaryUnavailable, "no ggen backend for %s runs here (%s)", r.platform, describe(failures))
}

// listDevices runs `ggen devices` with the first binary in binaryDir that runs, the fallback's first,
// else with ggen-probe, else, when the manifest has none for the platform,
// with the downloaded fallback: Metal on macOS arm64, CPU elsewhere.
func listDevices(ctx context.Context, o binaryOptions) ([]Device, error) {
	r, err := newResolver(o)
	if err != nil {
		return nil, err
	}
	listed, err := r.findDevices(ctx)
	return listed, settled(ctx, ioUnavailable(r.dir, err))
}

func (r *resolver) findDevices(ctx context.Context) ([]Device, error) {
	fallback := relayBackend(r.platform)
	installed := r.installed()
	if i := slices.Index(installed, fallback); i > 0 {
		installed = slices.Insert(slices.Delete(installed, i, i+1), 0, fallback)
	}
	listers := make([]lister, len(installed))
	for i, b := range installed {
		listers[i] = resolvedLister(ctx, binaryOptions{binaryDir: r.binaryDir, releases: r.releases}, b)
	}
	var failures []listerFailure
	name, listed := firstDevices(ctx, listers, &failures)
	if name == "" {
		name, listed = firstDevices(ctx, r.downloadedListers(ctx, slices.Contains(installed, fallback)), &failures)
	}
	switch {
	case name != "":
		return listed, nil
	case ctx.Err() != nil:
		return nil, ctx.Err()
	case len(failures) == 0:
		return nil, errorf(CodeBinaryUnavailable, "no ggen binary for %s in %s and download is false", r.platform, r.dir)
	case len(failures) == 1:
		return nil, failures[0].err
	}
	code := CodeBinaryUnavailable
	if e, ok := failures[len(failures)-1].err.(*Error); ok {
		code = e.Code
	}
	return nil, &Error{Code: code, Message: describe(failures)}
}

// downloadedListers are the probe's, or the fallback's where the manifest has no probe.
func (r *resolver) downloadedListers(ctx context.Context, hasFallback bool) []lister {
	source, err := savedManifest(r.dir, r.version)
	if err != nil {
		source = nil
	}
	if source == nil && r.download {
		source, _ = releaseManifest(ctx, r.dir, r.version, r.releases)
	}
	if source != nil {
		if probe, ok := source.Probes[r.platform]; ok {
			if r.download || exists(probePath(r.dir, r.platform, probe)) {
				return []lister{r.probeLister(ctx, probe)}
			}
			return nil
		}
	}
	if r.download && !hasFallback {
		return []lister{resolvedLister(ctx, r.binaryOptions, relayBackend(r.platform))}
	}
	return nil
}

// messageOf is the message of an *Error, else the error's text.
func messageOf(err error) string {
	if e, ok := err.(*Error); ok {
		return e.Message
	}
	return err.Error()
}
