package ggen

import (
	"context"
	"fmt"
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
}

func newResolver(o binaryOptions) (*resolver, error) {
	p, err := platform()
	if err != nil {
		return nil, err
	}
	r := &resolver{binaryOptions: o, version: ServerVersion, platform: p}
	if r.binaryDir == "" {
		if r.binaryDir, err = defaultBinaryDir(r.version); err != nil {
			return nil, err
		}
	}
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
	return res, settled(ctx, ioUnavailable(r.binaryDir, err))
}

// settled is ctx's error in place of a failure while ctx ended.
func settled(ctx context.Context, err error) error {
	if err != nil && ctx.Err() != nil {
		return ctx.Err()
	}
	return err
}

func (r *resolver) choose(ctx context.Context, backend string) (resolved, error) {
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

func (r *resolver) known() (*manifest, error) { return savedManifest(r.binaryDir, r.version) }

func (r *resolver) mergedManifest(ctx context.Context) (*manifest, error) {
	if r.merged != nil {
		return r.merged, nil
	}
	release, err := releaseManifest(ctx, r.binaryDir, r.version, r.releases)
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
		for key, e := range source.Archives {
			m.Archives[key] = e
		}
		for key, e := range source.Probes {
			m.Probes[key] = e
		}
	}
	r.merged = m
	return m, nil
}

func (r *resolver) ensure(ctx context.Context, backend string) (string, error) {
	path := executable(r.binaryDir, r.platform, backend)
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
		recorded, readErr := os.ReadFile(filepath.Join(r.binaryDir, key, archiveDigest))
		switch {
		case expected == "" || readErr != nil:
			if err := checkVersion(ctx, path, r.version); err != nil {
				return "", err
			}
		case !strings.EqualFold(strings.TrimSpace(string(recorded)), expected):
			return "", errorf(CodeBinaryUnavailable,
				"%s holds another archive than the manifest of %s; remove it", filepath.Join(r.binaryDir, key), r.version)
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
	if err := install(ctx, source, r.binaryDir, r.platform, backend, r.onDownload); err != nil {
		return "", err
	}
	return path, nil
}

func (r *resolver) installed() []string {
	names, _ := os.ReadDir(r.binaryDir)
	var found []string
	for _, name := range names {
		backend, ok := strings.CutPrefix(name.Name(), r.platform+"-")
		if ok && slices.Contains(backends, backend) && exists(executable(r.binaryDir, r.platform, backend)) {
			found = append(found, backend)
		}
	}
	return found
}

type lister struct {
	name string
	list func() ([]Device, error)
}

// detect returns the backend auto chooses, and whether a better one may be missing from the saved manifest.
func (r *resolver) detect(ctx context.Context, remote bool) (string, bool, error) {
	if r.platform == "darwin-arm64" {
		return "metal", false, nil
	}
	installed := r.installed()
	var source *manifest
	unreachable := ""
	consulted := false
	if r.download {
		local, err := r.known()
		if err != nil {
			return "", false, err
		}
		if !remote && local != nil {
			source = local
		} else if remote || !slices.ContainsFunc(autoOrder, func(b string) bool { return slices.Contains(installed, b) }) {
			consulted = true
			if source, err = r.mergedManifest(ctx); err != nil {
				unreachable = fmt.Sprintf(" (%s)", messageOf(err))
			}
		}
	}
	archives := map[string]entry{}
	if source != nil {
		archives = source.Archives
	}
	inArchives := func(b string) bool { _, ok := archives[r.platform+"-"+b]; return ok }
	var candidates []string
	for _, b := range autoOrder {
		if slices.Contains(installed, b) || inArchives(b) {
			candidates = append(candidates, b)
		}
	}
	if len(candidates) == 0 {
		where := r.binaryDir
		if r.download {
			where += " or the manifest of " + r.version
		}
		return "", false, errorf(CodeBinaryUnavailable, "no ggen binary for %s in %s%s", r.platform, where, unreachable)
	}
	if (consulted || !r.download) && slices.Equal(candidates, []string{"cpu"}) {
		return "cpu", false, nil
	}

	var order []string
	for _, b := range candidates {
		if b == "cpu" {
			order = append(order, b)
		}
	}
	for _, b := range candidates {
		if b != "cpu" && slices.Contains(installed, b) {
			order = append(order, b)
		}
	}
	for _, b := range candidates {
		if b != "cpu" && !slices.Contains(installed, b) {
			order = append(order, b)
		}
	}
	listers := make([]lister, 0, len(order)+1)
	for _, b := range order {
		listers = append(listers, lister{b, func() ([]Device, error) {
			path, err := r.ensure(ctx, b)
			if err != nil {
				return nil, err
			}
			return devices(ctx, path)
		}})
	}
	if source != nil {
		probe, ok := source.Probes[r.platform]
		first := slices.IndexFunc(order, func(b string) bool { return !slices.Contains(installed, b) })
		if ok && first >= 0 {
			listers = slices.Insert(listers, first, lister{"ggen-probe", func() ([]Device, error) {
				path, err := ensureProbe(ctx, r.binaryDir, r.platform, probe)
				if err != nil {
					return nil, err
				}
				return probeDevices(ctx, path)
			}})
		}
	}
	var failures []string
	for _, l := range listers {
		listed, err := l.list()
		if err != nil {
			if ctx.Err() != nil {
				return "", false, ctx.Err()
			}
			failures = append(failures, l.name+": "+messageOf(err))
			continue
		}
		var usable []string
		for _, b := range candidates {
			if slices.ContainsFunc(listed, func(d Device) bool { return d.Backend == b }) {
				usable = append(usable, b)
			}
		}
		if len(usable) > 0 {
			better := autoOrder[:slices.Index(autoOrder, usable[0])]
			missing := r.download && !consulted && slices.ContainsFunc(better, func(b string) bool {
				return slices.ContainsFunc(listed, func(d Device) bool { return d.Backend == b }) &&
					!slices.Contains(installed, b) && !inArchives(b)
			})
			return usable[0], missing, nil
		}
		failures = append(failures, fmt.Sprintf("%s: none of %s has a device", l.name, strings.Join(candidates, ", ")))
		break
	}
	return "", false, errorf(CodeBinaryUnavailable, "no ggen backend for %s runs here (%s)", r.platform, strings.Join(failures, "; "))
}

// listDevices runs `ggen devices` with the first binary in binaryDir that runs, the fallback's first,
// else with ggen-probe, else with the downloaded fallback: Metal on macOS arm64, CPU elsewhere.
func listDevices(ctx context.Context, o binaryOptions) ([]Device, error) {
	r, err := newResolver(o)
	if err != nil {
		return nil, err
	}
	listed, err := r.findDevices(ctx)
	return listed, settled(ctx, ioUnavailable(r.binaryDir, err))
}

func (r *resolver) findDevices(ctx context.Context) ([]Device, error) {
	fallback := relayBackend(r.platform)
	var installed []string
	for _, b := range append([]string{fallback}, slices.DeleteFunc(slices.Clone(backends), func(b string) bool { return b == fallback })...) {
		if exists(executable(r.binaryDir, r.platform, b)) {
			installed = append(installed, b)
		}
	}
	var errs []error
	tried := slices.Clone(installed)
	for _, b := range installed {
		res, err := resolveBinary(ctx, binaryOptions{binaryDir: r.binaryDir, releases: r.releases}, b)
		if err == nil {
			var listed []Device
			if listed, err = devices(ctx, res.path); err == nil {
				return listed, nil
			}
		}
		errs = append(errs, err)
	}
	source, err := savedManifest(r.binaryDir, r.version)
	if err != nil {
		source = nil
	}
	if source == nil && r.download {
		source, _ = releaseManifest(ctx, r.binaryDir, r.version, r.releases)
	}
	if source != nil {
		probe, ok := source.Probes[r.platform]
		if ok && (r.download || exists(probePath(r.binaryDir, r.platform, probe))) {
			tried = append(tried, "ggen-probe")
			path, err := ensureProbe(ctx, r.binaryDir, r.platform, probe)
			if err == nil {
				var listed []Device
				if listed, err = probeDevices(ctx, path); err == nil {
					return listed, nil
				}
			}
			errs = append(errs, err)
		}
	}
	if r.download && !slices.Contains(installed, fallback) {
		tried = append(tried, fallback)
		res, err := resolveBinary(ctx, r.binaryOptions, fallback)
		if err == nil {
			var listed []Device
			if listed, err = devices(ctx, res.path); err == nil {
				return listed, nil
			}
		}
		errs = append(errs, err)
	}
	if ctx.Err() != nil {
		return nil, ctx.Err()
	}
	switch len(errs) {
	case 0:
		return nil, errorf(CodeBinaryUnavailable, "no ggen binary for %s in %s and download is false", r.platform, r.binaryDir)
	case 1:
		return nil, errs[0]
	}
	parts := make([]string, len(errs))
	for i, err := range errs {
		parts[i] = tried[i] + ": " + messageOf(err)
	}
	code := CodeBinaryUnavailable
	if e, ok := errs[len(errs)-1].(*Error); ok {
		code = e.Code
	}
	return nil, &Error{Code: code, Message: strings.Join(parts, "; ")}
}

// messageOf is the message of an *Error, else the error's text.
func messageOf(err error) string {
	if e, ok := err.(*Error); ok {
		return e.Message
	}
	return err.Error()
}
