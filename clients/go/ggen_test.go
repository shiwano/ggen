package ggen

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net"
	"os"
	"path/filepath"
	"reflect"
	"slices"
	"strings"
	"sync"
	"syscall"
	"testing"
	"time"
)

func image(seed int64) Krea2ImageGenerate {
	return Krea2ImageGenerate{
		Inputs: Krea2ImageGenerateInputs{Prompt: "A white ceramic teapot.", Width: 256, Height: 256},
		Params: Krea2ImageGenerateParams{Seed: new(seed)},
	}
}

func rain() StableAudioAudioGenerate {
	return StableAudioAudioGenerate{
		Inputs: StableAudioAudioGenerateInputs{Prompt: "Rain."},
		Params: StableAudioAudioGenerateParams{Steps: new(1000)},
	}
}

func wantCode(t *testing.T, err error, code Code) *Error {
	t.Helper()
	e := asError(t, err)
	if e.Code != code {
		t.Fatalf("want %s, got %s: %s", code, e.Code, e.Message)
	}
	return e
}

func TestOutputsCanBeReadStreamedAndSavedAndUnsavedOnesGoAtClose(t *testing.T) {
	ctx := context.Background()
	g, err := Open(ctx, fakeOptions(t)...)
	if err != nil {
		t.Fatal(err)
	}
	out := t.TempDir()
	first, err := g.Run(ctx, image(1), WithJobID("kept"))
	if err != nil {
		t.Fatal(err)
	}
	second, err := g.Run(ctx, image(2))
	if err != nil {
		t.Fatal(err)
	}
	data, err := first.Image.Bytes()
	if err != nil || int64(len(data)) != first.Image.Size {
		t.Fatalf("bytes: %d, %v", len(data), err)
	}
	file, err := first.Image.Open()
	if err != nil {
		t.Fatal(err)
	}
	streamed, _ := io.ReadAll(file)
	file.Close()
	if string(streamed) != string(data) {
		t.Fatal("the stream differs from the bytes")
	}

	saved := filepath.Join(out, "nested", "teapot.png")
	if err := first.Image.Save(saved); err != nil {
		t.Fatal(err)
	}
	if path, _ := first.Image.Path(); path != saved {
		t.Fatalf("path: %s", path)
	}
	again, err := g.Run(ctx, image(1), WithJobID("kept"))
	if err != nil {
		t.Fatal(err)
	}
	if path, _ := again.Image.Path(); path != saved {
		t.Fatalf("resubmitted path: %s", path)
	}
	moved := filepath.Join(out, "moved.png")
	if err := again.Image.Save(moved); err != nil {
		t.Fatal(err)
	}
	if path, _ := first.Image.Path(); path != moved {
		t.Fatalf("path after a move by another result: %s", path)
	}

	other, err := g.Run(ctx, image(3))
	if err != nil {
		t.Fatal(err)
	}
	overwritten := filepath.Join(out, "overwritten.png")
	if err := other.Image.Save(overwritten); err != nil {
		t.Fatal(err)
	}
	if err := first.Image.Save(overwritten); err != nil {
		t.Fatal(err)
	}
	if _, err := other.Image.Path(); err == nil {
		t.Fatal("an overwritten file has a path")
	}

	unsaved, _ := second.Image.Path()
	if err := g.Close(); err != nil {
		t.Fatal(err)
	}
	if _, err := os.Stat(unsaved); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("%s outlived Close: %v", unsaved, err)
	}
	if _, err := os.Stat(overwritten); err != nil {
		t.Fatal(err)
	}
}

func TestAJobAndItsUnsavedOutputsGoAfterOutputTTL(t *testing.T) {
	ctx := t.Context()
	g := openFake(t, WithOutputTTL(2))
	run := func(id string) *Image {
		t.Helper()
		result, err := g.Run(ctx, image(1), WithJobID(id))
		if err != nil {
			t.Fatal(err)
		}
		return result.Image
	}
	kept := run("kept")
	saved := filepath.Join(t.TempDir(), "teapot.png")
	if err := kept.Save(saved); err != nil {
		t.Fatal(err)
	}
	unsaved, _ := run("unsaved").Path()
	deadline := time.Now().Add(30 * time.Second)
	for {
		if _, err := os.Stat(unsaved); errors.Is(err, os.ErrNotExist) {
			break
		}
		if time.Now().After(deadline) {
			t.Fatalf("%s outlived the TTL", unsaved)
		}
		time.Sleep(50 * time.Millisecond)
	}
	if path, err := kept.Path(); err != nil || path != saved {
		t.Fatalf("path: %s, %v", path, err)
	}
	if _, err := os.Stat(saved); err != nil {
		t.Fatal(err)
	}
	if path, _ := run("kept").Path(); path == saved {
		t.Fatal("the job run again has the saved path")
	}
}

func TestJobsRunConcurrentlyAndReportStatusAndProgress(t *testing.T) {
	g := openFake(t)
	ctx := context.Background()
	var seen []Progress
	var wg sync.WaitGroup
	var speech *Qwen3TtsAudioSpeechResult
	var speechErr error
	wg.Go(func() {
		speech, speechErr = g.Run(ctx, Qwen3TtsAudioSpeech{
			Inputs: Qwen3TtsAudioSpeechInputs{Prompt: "Hello.", References: []VoiceReference{{Audio: Media{Path: filepath.Join(mediaDir, "voice.wav")}}}},
		})
	})
	req := image(1)
	req.Params.Steps = new(40)
	res, err := g.Run(ctx, req, WithProgress(func(p Progress) { seen = append(seen, p) }))
	wg.Wait()
	if err != nil || speechErr != nil {
		t.Fatal(err, speechErr)
	}
	if res.Image.Width != 256 || speech.Audio.Channels != 1 {
		t.Fatalf("got %+v, %+v", res.Image, speech.Audio)
	}
	if seen[0].Status != "queued" {
		t.Fatalf("first progress: %+v", seen[0])
	}
	found := false
	for _, p := range seen {
		found = found || p.Status == "running" && p.Fraction != nil
	}
	if !found {
		t.Fatalf("no running fraction in %+v", seen)
	}
}

func TestGenerateFromGoroutines(t *testing.T) {
	g := openFake(t)
	var wg sync.WaitGroup
	errs := make([]error, 3)
	for i := range 3 {
		wg.Go(func() {
			res, err := g.Run(context.Background(), image(int64(i)))
			if err == nil && res.Image.Width != 256 {
				err = fmt.Errorf("width %d", res.Image.Width)
			}
			errs[i] = err
		})
	}
	wg.Wait()
	if err := errors.Join(errs...); err != nil {
		t.Fatal(err)
	}
}

func TestACancelledContextCancelsTheJob(t *testing.T) {
	g := openFake(t)
	ctx, cancel := context.WithCancel(context.Background())
	_, err := g.Run(ctx, rain(), WithProgress(func(p Progress) {
		if p.Fraction != nil {
			cancel()
		}
	}))
	if !errors.Is(err, context.Canceled) {
		t.Fatalf("want context.Canceled, got %v", err)
	}
	if _, err := g.Run(context.Background(), image(1)); err != nil {
		t.Fatal(err)
	}
	timeout, stop := context.WithTimeout(context.Background(), 50*time.Millisecond)
	defer stop()
	if _, err := g.Run(timeout, rain()); !errors.Is(err, context.DeadlineExceeded) {
		t.Fatalf("want context.DeadlineExceeded, got %v", err)
	}
	if _, err := g.Run(timeout, image(1)); !errors.Is(err, context.DeadlineExceeded) {
		t.Fatalf("an ended context submits: %v", err)
	}
}

func TestCloseCancelsRunningJobs(t *testing.T) {
	g, err := Open(context.Background(), fakeOptions(t)...)
	if err != nil {
		t.Fatal(err)
	}
	done := make(chan error, 1)
	go func() {
		_, err := g.Run(context.Background(), rain())
		done <- err
	}()
	time.Sleep(100 * time.Millisecond)
	if err := g.Close(); err != nil {
		t.Fatal(err)
	}
	wantCode(t, <-done, CodeCancelled)
	if err := g.Close(); err != nil {
		t.Fatal(err)
	}
	wantCode(t, func() error { _, err := g.Run(context.Background(), image(1)); return err }(), CodeProcessExited)
}

func TestAProcessThatDiedFailsJobsWithProcessExitedAndItsStderr(t *testing.T) {
	g := openFake(t)
	done := make(chan error, 1)
	go func() {
		_, err := g.Run(context.Background(), rain())
		done <- err
	}()
	time.Sleep(100 * time.Millisecond)
	process, err := os.FindProcess(g.PID())
	if err != nil {
		t.Fatal(err)
	}
	if err := process.Kill(); err != nil {
		t.Fatal(err)
	}
	running := wantCode(t, <-done, CodeProcessExited)
	_, err = g.Run(context.Background(), image(1))
	after := wantCode(t, err, CodeProcessExited)
	if running.Stderr != after.Stderr {
		t.Fatalf("stderr differs: %q, %q", running.Stderr, after.Stderr)
	}
}

func TestAJobIDResubmittedWhileRunningIsAConflict(t *testing.T) {
	g := openFake(t)
	ctx := context.Background()
	req := image(1)
	req.Params.Steps = new(10)
	started := make(chan struct{})
	done := make(chan error, 1)
	go func() {
		_, err := g.Run(ctx, req, WithJobID("same"), WithProgress(func(Progress) {
			select {
			case <-started:
			default:
				close(started)
			}
		}))
		done <- err
	}()
	<-started
	_, err := g.Run(ctx, image(1), WithJobID("same"))
	wantCode(t, err, CodeJobConflict)
	if err := <-done; err != nil {
		t.Fatal(err)
	}
}

func TestAJobIDThatIsNotUTF8IsRefusedBeforeSending(t *testing.T) {
	g := openFake(t)
	_, err := g.Run(context.Background(), image(1), WithJobID("\xff"))
	if e := wantCode(t, err, CodeInputInvalid); e.Field != "id" {
		t.Fatalf("field: %s", e.Field)
	}
}

func TestAResultIsTheTypeOfItsKindAndFormats(t *testing.T) {
	g := openFake(t)
	ctx := context.Background()
	video := Ltx2VideoGenerate{
		Inputs: Ltx2VideoGenerateInputs{Prompt: "Steam.", Width: 64, Height: 64},
		Params: Ltx2VideoGenerateParams{Length: new(9)},
	}
	webm, err := g.Run(ctx, video)
	if err != nil {
		t.Fatal(err)
	}
	if webm.Video == nil || webm.Frames != nil || webm.Image != nil || webm.Audio != nil {
		t.Fatalf("webm: %+v", webm)
	}
	video.Formats = VideoFormats{Images: "png"}
	frames, err := g.Run(ctx, video)
	if err != nil {
		t.Fatal(err)
	}
	if frames.Video != nil || len(frames.Frames.Items) != 9 || frames.Image != nil || frames.Audio != nil {
		t.Fatalf("frames: %+v", frames)
	}
	if frames.Request.Formats.Images != "png" || frames.Request.Params.Seed == nil || *frames.Request.Params.Steps <= 0 {
		t.Fatalf("request: %+v", frames.Request)
	}
	video.Formats = VideoFormats{Image: "png", Frame: new(3)}
	frame, err := g.Run(ctx, video)
	if err != nil {
		t.Fatal(err)
	}
	if frame.Frames != nil || frame.Image.MediaType != "image/png" || frame.Video != nil || frame.Audio != nil {
		t.Fatalf("frame: %+v", frame)
	}
	if f := frame.Request.Formats.Frame; f == nil || *f != 3 {
		t.Fatalf("request: %+v", frame.Request)
	}
	video.Formats = VideoFormats{Frames: []int{0, -1}}
	beside, err := g.Run(ctx, video)
	if err != nil {
		t.Fatal(err)
	}
	if beside.Video == nil || len(beside.Frames.Items) != 2 || !slices.Equal(beside.Request.Formats.Frames, []int{0, 8}) {
		t.Fatalf("beside: %+v", beside)
	}
	video.Formats = VideoFormats{Audio: "wav"}
	audio, err := g.Run(ctx, video)
	if err != nil {
		t.Fatal(err)
	}
	if audio.Video != nil || audio.Frames != nil || audio.Image != nil || audio.Audio.MediaType != "audio/wav" {
		t.Fatalf("audio: %+v", audio)
	}
}

func TestAProgressCallbackRunsOnTheWaitingGoroutineAndMayRun(t *testing.T) {
	g := openFake(t)
	ctx := context.Background()
	var nested *Krea2ImageGenerateResult
	var nestedErr error
	_, err := g.Run(ctx, image(1), WithProgress(func(p Progress) {
		if p.Status == "running" && nested == nil && nestedErr == nil {
			nested, nestedErr = g.Run(ctx, image(2))
		}
	}))
	if err != nil || nestedErr != nil {
		t.Fatal(err, nestedErr)
	}
	if nested.Image == nil {
		t.Fatal("no nested image")
	}
}

func TestAProgressCallbackThatPanicsCancelsOnlyItsOwnJob(t *testing.T) {
	g := openFake(t)
	ctx := context.Background()
	func() {
		defer func() {
			if recover() != "callback" {
				t.Fatal("the panic did not reach the caller")
			}
		}()
		_, _ = g.Run(ctx, rain(), WithJobID("panicked"), WithProgress(func(p Progress) {
			if p.Fraction != nil {
				panic("callback")
			}
		}))
	}()
	if _, err := g.Run(ctx, image(1)); err != nil {
		t.Fatal(err)
	}
	deadline := time.Now().Add(10 * time.Second)
	for {
		_, err := g.Run(ctx, rain(), WithJobID("panicked"))
		var e *Error
		if !errors.As(err, &e) || e.Code != CodeJobConflict {
			wantCode(t, err, CodeCancelled)
			return
		}
		if time.Now().After(deadline) {
			t.Fatal("the job of the panicked callback still runs")
		}
		time.Sleep(20 * time.Millisecond)
	}
}

func TestARequestOverTheSessionLineLimitIsRefusedBeforeSending(t *testing.T) {
	g := openFake(t)
	req := image(1)
	req.Inputs.Prompt = strings.Repeat("a", 17<<20)
	_, err := g.Run(context.Background(), req)
	wantCode(t, err, CodePayloadTooLarge)
	if _, err := g.Run(context.Background(), image(1)); err != nil {
		t.Fatal(err)
	}
}

func TestRawRequestsTakeMediaPaths(t *testing.T) {
	g := openFake(t)
	res, err := g.Run(context.Background(), Raw{
		Kind:   "qwen3_tts/audio.speech",
		Inputs: map[string]any{"prompt": "Hello.", "references": []map[string]any{{"audio": filepath.Join(mediaDir, "voice.wav")}}},
	})
	if err != nil {
		t.Fatal(err)
	}
	if audio := res.Outputs["audio"].(*Audio); audio.Channels != 1 {
		t.Fatalf("channels: %d", audio.Channels)
	}
	var request struct {
		Kind string `json:"kind"`
	}
	if err := json.Unmarshal(res.Request, &request); err != nil || request.Kind != "qwen3_tts/audio.speech" {
		t.Fatalf("request: %s, %v", res.Request, err)
	}
}

func TestVideoInputsEncodeAFileOrFrames(t *testing.T) {
	inputs := []VideoInput{
		{Path: "clip.webm"},
		{Frames: []Media{{Path: "0.png"}, {Path: "1.png"}}, FPS: 24},
		{Frames: []Media{{Path: "0.png"}}, FPS: 12.5, Audio: &Media{Path: "voice.wav"}},
	}
	data, err := json.Marshal(inputs)
	if err != nil {
		t.Fatal(err)
	}
	want := `[{"path":"clip.webm"},{"fps":24,"frames":[{"path":"0.png"},{"path":"1.png"}]},` +
		`{"audio":{"path":"voice.wav"},"fps":12.5,"frames":[{"path":"0.png"}]}]`
	if string(data) != want {
		t.Fatalf("got %s", data)
	}
	var decoded []VideoInput
	if err := json.Unmarshal(data, &decoded); err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(decoded, inputs) {
		t.Fatalf("got %+v", decoded)
	}
}

func TestTheRequestOfAResultHasTheUploadOfEachMediaInput(t *testing.T) {
	g := openFake(t)
	res, err := g.Run(context.Background(), Qwen3TtsAudioSpeech{
		Inputs: Qwen3TtsAudioSpeechInputs{Prompt: "Hello.", References: []VoiceReference{{Audio: Media{Path: filepath.Join(mediaDir, "voice.wav")}}}},
	})
	if err != nil {
		t.Fatal(err)
	}
	references := res.Request.Inputs.References
	if len(references) != 1 || references[0].Audio.Path != "" || !strings.HasPrefix(references[0].Audio.Upload, "sha256:") {
		t.Fatalf("references: %+v", references)
	}
}

func TestBundleTakesBinaryDirAndBackendsTogether(t *testing.T) {
	for _, c := range []struct {
		options BundleOptions
		field   string
	}{
		{BundleOptions{BinaryDir: t.TempDir()}, "backends"},
		{BundleOptions{Backends: []string{"cpu"}}, "binaryDir"},
	} {
		err := Bundle(context.Background(), c.options)
		if e := wantCode(t, err, CodeInputInvalid); e.Field != c.field || e.Message != "binaryDir, backends: only together" {
			t.Fatalf("got %+v", e)
		}
	}
}

func TestDownloadFalseFetchesNoWeights(t *testing.T) {
	g := openFake(t, WithDownload(false))
	_, err := g.Run(context.Background(), image(1))
	wantCode(t, err, CodeModelUnavailable)
}

func TestDeviceSelectsTheIndexOfADeviceOfTheBackend(t *testing.T) {
	openFake(t, WithDevice(0))
	_, err := Open(context.Background(), append(fakeOptions(t), WithDevice(1))...)
	if e := asError(t, err); !strings.Contains(e.Message, "unavailable device index") {
		t.Fatalf("message: %s", e.Message)
	}
}

func TestOptionsOfALocalSessionAreRefusedWithURLAndAPIKeyWithoutIt(t *testing.T) {
	ctx := context.Background()
	bin := testBinaryDir(t)
	_, err := Open(ctx, WithBinaryDir(bin), WithURL("http://127.0.0.1:1"), WithDevice(1), WithBackend("cpu"), WithModelDir(t.TempDir()))
	relay := wantCode(t, err, CodeInputInvalid)
	if relay.Field != "modelDir" || relay.Message != "modelDir, backend, device: only without url" {
		t.Fatalf("got %+v", relay)
	}
	_, err = Open(ctx, WithBinaryDir(bin), WithAPIKey("secret"))
	if local := wantCode(t, err, CodeInputInvalid); local.Field != "apiKey" {
		t.Fatalf("got %+v", local)
	}
}

func TestAnUnknownBackendIsRefused(t *testing.T) {
	_, err := Open(context.Background(), append(fakeOptions(t), WithBackend("opengl"))...)
	if e := wantCode(t, err, CodeInputInvalid); e.Field != "backend" {
		t.Fatalf("field: %s", e.Field)
	}
}

func TestHealthReportsTheDeviceAndTheLoadedModelAndFailsOnceClosed(t *testing.T) {
	ctx := context.Background()
	g, err := Open(ctx, fakeOptions(t)...)
	if err != nil {
		t.Fatal(err)
	}
	idle, err := g.Health(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if idle.Backend != "cpu" || idle.Device != 0 || idle.Loaded != nil || g.Backend() != "cpu" {
		t.Fatalf("idle: %+v", idle)
	}
	if _, err := g.Run(ctx, image(1)); err != nil {
		t.Fatal(err)
	}
	loaded, err := g.Health(ctx)
	if err != nil || loaded.Loaded == nil || loaded.Loaded.Family != "krea2" {
		t.Fatalf("loaded: %+v, %v", loaded, err)
	}
	g.Close()
	if _, err := g.Health(ctx); err == nil {
		t.Fatal("health after Close")
	}
}

func TestFetchDownloadsTheWeightsOfAKind(t *testing.T) {
	g := openFake(t)
	if err := g.Fetch(context.Background(), FetchRequest{Kind: "krea2/image.generate"}); err != nil {
		t.Fatal(err)
	}
	err := g.Fetch(context.Background(), FetchRequest{Kind: "nope"})
	if e := wantCode(t, err, CodeUnsupported); e.Field != "model.kind" {
		t.Fatalf("field: %s", e.Field)
	}
}

func TestAMissingBinaryWithDownloadFalseIsBinaryUnavailable(t *testing.T) {
	for _, backend := range []string{"cpu", "auto"} {
		_, err := Open(context.Background(), WithBinaryDir(t.TempDir()), WithBackend(backend), WithDownload(false))
		wantCode(t, err, CodeBinaryUnavailable)
	}
}

func TestAnInterruptedStartEndsTheProcess(t *testing.T) {
	if isWindows() {
		t.Skip("a shell script binary")
	}
	dir := t.TempDir()
	p, _ := platform()
	exe := executable(filepath.Join(dir, ServerVersion), p, "cpu")
	if err := os.MkdirAll(filepath.Dir(exe), 0o755); err != nil {
		t.Fatal(err)
	}
	pidFile := filepath.Join(dir, "pid")
	script := fmt.Sprintf("#!/bin/sh\n[ \"$1\" = --version ] && { echo \"ggen %s\"; exit; }\necho $$ > %s\nexec sleep 30\n", ServerVersion, pidFile)
	if err := os.WriteFile(exe, []byte(script), 0o755); err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithTimeout(context.Background(), time.Second)
	defer cancel()
	if _, err := Open(ctx, WithBinaryDir(dir), WithBackend("cpu")); !errors.Is(err, context.DeadlineExceeded) {
		t.Fatalf("want context.DeadlineExceeded, got %v", err)
	}
	data, err := os.ReadFile(pidFile)
	if err != nil {
		t.Fatal(err)
	}
	var pid int
	fmt.Sscan(string(data), &pid)
	process, _ := os.FindProcess(pid)
	if err := process.Signal(syscall.Signal(0)); err == nil {
		t.Fatalf("process %d still runs: %v", pid, err)
	}
}

func TestABinaryDirThatIsAFileIsBinaryUnavailable(t *testing.T) {
	file := filepath.Join(t.TempDir(), "file")
	if err := os.WriteFile(file, nil, 0o644); err != nil {
		t.Fatal(err)
	}
	_, err := Open(context.Background(), WithBinaryDir(file), WithBackend("cpu"))
	wantCode(t, err, CodeBinaryUnavailable)
}

func TestASessionThatFailsToStartReportsItsError(t *testing.T) {
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	port := listener.Addr().(*net.TCPAddr).Port
	listener.Close()
	_, err = Open(context.Background(), WithBinaryDir(testBinaryDir(t)), WithURL(fmt.Sprintf("http://127.0.0.1:%d", port)))
	asError(t, err)
}

func TestURLRelaysJobsToAServerWithTheAPIKey(t *testing.T) {
	ctx := context.Background()
	port := serve(t, []string{"--engine", "fake", "--model-dir", t.TempDir()}, "GGEN_API_KEY=secret")
	url := fmt.Sprintf("http://127.0.0.1:%d", port)
	bin := testBinaryDir(t)
	g, err := Open(ctx, WithBinaryDir(bin), WithURL(url), WithAPIKey("secret"), WithDownload(false))
	if err != nil {
		t.Fatal(err)
	}
	defer g.Close()
	res, err := g.Run(ctx, image(1))
	if err != nil || res.Image.Height != 256 {
		t.Fatalf("got %+v, %v", res, err)
	}
	health, err := g.Health(ctx)
	if err != nil || health.Loaded == nil || health.Loaded.Family != "krea2" {
		t.Fatalf("health: %+v, %v", health, err)
	}
	if _, err := Open(ctx, WithBinaryDir(bin), WithURL(url), WithAPIKey("wrong")); err == nil {
		t.Fatal("a wrong API key opened")
	}
}

func TestTheCallersAPIKeyIsNotPassedOn(t *testing.T) {
	ctx := context.Background()
	bin := testBinaryDir(t)
	t.Setenv("GGEN_API_KEY", "secret")
	open, err := Serve(ctx, WithBinaryDir(bin), WithModelDir(t.TempDir()), WithBackend("cpu"), WithEngine("fake"))
	if err != nil {
		t.Fatal(err)
	}
	defer open.Close()
	g, err := Open(ctx, WithBinaryDir(bin), WithURL(open.URL()))
	if err != nil {
		t.Fatal(err)
	}
	g.Close()
	keyed, err := Serve(ctx, WithBinaryDir(bin), WithModelDir(t.TempDir()), WithBackend("cpu"), WithEngine("fake"), WithAPIKey("secret"))
	if err != nil {
		t.Fatal(err)
	}
	defer keyed.Close()
	_, err = Open(ctx, WithBinaryDir(bin), WithURL(keyed.URL()))
	if e := asError(t, err); e.Code != CodeUnauthorized {
		t.Fatalf("code %s", e.Code)
	}
}

func TestAnEmptyAPIKeyStartsNoServer(t *testing.T) {
	if _, err := Serve(context.Background(), WithBinaryDir(testBinaryDir(t)), WithModelDir(t.TempDir()), WithBackend("cpu"), WithEngine("fake"), WithAPIKey("")); err == nil {
		t.Fatal("a server started with an empty API key")
	}
}

func TestAnUnknownKindIsRejected(t *testing.T) {
	g := openFake(t)
	_, err := g.Run(context.Background(), Raw{Kind: "constructor", Inputs: map[string]any{"prompt": "x"}})
	asError(t, err)
}

func TestACancelReachesOnlyTheJobItWasFor(t *testing.T) {
	s := &session{pending: map[string]*job{}, outWake: make(chan struct{}, 1)}
	rejected := &job{id: "same"}
	resubmitted := &job{id: "same"}
	s.pending["same"] = resubmitted
	s.cancel(rejected)
	if len(s.outbox) != 0 {
		t.Fatalf("a cancel of an ended job was sent: %q", s.outbox)
	}
	s.cancel(resubmitted)
	if len(s.outbox) != 1 {
		t.Fatalf("outbox: %q", s.outbox)
	}
}

func TestServeStartsAServerThatURLRelaysToAndCloseEndsIt(t *testing.T) {
	ctx := context.Background()
	bin := testBinaryDir(t)
	server, err := Serve(ctx, WithBinaryDir(bin), WithModelDir(t.TempDir()), WithBackend("cpu"), WithEngine("fake"), WithHost("0.0.0.0"), WithAPIKey("secret"))
	if err != nil {
		t.Fatal(err)
	}
	defer server.Close()
	if server.Backend() != "cpu" || server.Host() != "0.0.0.0" || server.URL() != fmt.Sprintf("http://127.0.0.1:%d", server.Port()) {
		t.Fatalf("backend %s, host %s, url %s", server.Backend(), server.Host(), server.URL())
	}
	g, err := Open(ctx, WithBinaryDir(bin), WithURL(server.URL()), WithAPIKey("secret"))
	if err != nil {
		t.Fatal(err)
	}
	res, err := g.Run(ctx, image(1))
	g.Close()
	if err != nil || res.Image.Height != 256 {
		t.Fatalf("got %+v, %v", res, err)
	}
	if err := server.Close(); err != nil {
		t.Fatal(err)
	}
	if err := server.Wait(); err != nil {
		t.Fatal(err)
	}
	process, _ := os.FindProcess(server.PID())
	if err := process.Signal(syscall.Signal(0)); err == nil {
		t.Fatalf("process %d still runs", server.PID())
	}
}

func TestAServerThatFailsToStartReportsItsError(t *testing.T) {
	_, err := Serve(context.Background(), WithBinaryDir(testBinaryDir(t)), WithBackend("cpu"), WithEngine("fake"), WithHost("localhost"))
	if e := wantCode(t, err, CodeProcessExited); !strings.Contains(e.Stderr, "localhost") {
		t.Fatalf("stderr: %s", e.Stderr)
	}
}

func TestAServerWhoseFirstLineIsNotTheListeningEventIsProcessExited(t *testing.T) {
	if isWindows() {
		t.Skip("a shell script binary")
	}
	dir := t.TempDir()
	p, _ := platform()
	exe := executable(filepath.Join(dir, ServerVersion), p, "cpu")
	if err := os.MkdirAll(filepath.Dir(exe), 0o755); err != nil {
		t.Fatal(err)
	}
	script := fmt.Sprintf("#!/bin/sh\n[ \"$1\" = --version ] && { echo \"ggen %s\"; exit; }\necho null\nexec sleep 60\n", ServerVersion)
	if err := os.WriteFile(exe, []byte(script), 0o755); err != nil {
		t.Fatal(err)
	}
	_, err := Serve(context.Background(), WithBinaryDir(dir), WithBackend("cpu"))
	wantCode(t, err, CodeProcessExited)
}

func TestAServerThatExitsOnItsOwnFailsWait(t *testing.T) {
	server, err := Serve(context.Background(), WithBinaryDir(testBinaryDir(t)), WithModelDir(t.TempDir()), WithBackend("cpu"), WithEngine("fake"))
	if err != nil {
		t.Fatal(err)
	}
	process, _ := os.FindProcess(server.PID())
	if err := process.Kill(); err != nil {
		t.Fatal(err)
	}
	<-server.Done()
	wantCode(t, server.Wait(), CodeProcessExited)
}

func TestURLIsRefusedByServeAndHostAndPortByOpen(t *testing.T) {
	ctx := context.Background()
	bin := testBinaryDir(t)
	_, err := Serve(ctx, WithBinaryDir(bin), WithURL("http://127.0.0.1:1"))
	if e := wantCode(t, err, CodeInputInvalid); e.Field != "url" {
		t.Fatalf("got %+v", e)
	}
	_, err = Open(ctx, WithBinaryDir(bin), WithPort(8080))
	if e := wantCode(t, err, CodeInputInvalid); e.Field != "port" || e.Message != "port: only with Serve" {
		t.Fatalf("got %+v", e)
	}
}
