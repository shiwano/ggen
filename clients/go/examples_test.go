package ggen_test

import (
	"context"
	"fmt"
	"os"
	"os/signal"
	"path/filepath"
	"testing"

	ggen "github.com/shiwano/ggen/clients/go"
)

// runExamples is the Go example of LIBRARY_API.md, with its files in dir.
func runExamples(ctx context.Context, dir string, opts ...ggen.Option) error {
	at := func(name string) string { return filepath.Join(dir, name) }
	g, err := ggen.Open(ctx, opts...)
	if err != nil {
		return err
	}
	defer g.Close()

	teapot, err := g.Generate(ctx, ggen.Krea2ImageGenerate{
		Inputs: ggen.Krea2ImageGenerateInputs{Prompt: "A white ceramic teapot.", Width: 1280, Height: 720},
		Params: ggen.Krea2ImageGenerateParams{Seed: ggen.Ptr[int64](1234567)},
	})
	if err != nil {
		return err
	}
	if err := teapot.Image.Save(at("teapot.png")); err != nil {
		return err
	}

	speech, err := g.Generate(ctx, ggen.Qwen3TtsAudioSpeech{
		Inputs: ggen.Qwen3TtsAudioSpeechInputs{
			Prompt:        "How are you today?",
			Audios:        []ggen.Media{{Path: at("voice.wav")}},
			ReferenceText: ggen.Ptr("Good morning."),
		},
	})
	if err != nil {
		return err
	}
	if err := speech.Audio.Save(at("speech.wav")); err != nil {
		return err
	}

	ctx, stop := signal.NotifyContext(ctx, os.Interrupt)
	defer stop()
	steam, err := g.Generate(ctx, ggen.Ltx2VideoGenerate{
		Inputs: ggen.Ltx2VideoGenerateInputs{
			Prompt: "Steam rises from the spout.",
			Images: []ggen.Media{{Path: at("teapot.png")}},
			Width:  768,
			Height: 448,
		},
	}, ggen.WithProgress(func(p ggen.Progress) { fmt.Println(p.Status, p.Stage, p.Completed, p.Total) }))
	if err != nil {
		return err
	}
	return steam.Video.Save(at("teapot.webm"))
}

func TestTheLibraryAPIExamplesRun(t *testing.T) {
	dir := t.TempDir()
	voice, err := os.ReadFile(filepath.Join("..", "..", "tests", "conformance", "media", "voice.wav"))
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "voice.wav"), voice, 0o644); err != nil {
		t.Fatal(err)
	}
	if err := runExamples(context.Background(), dir, ggen.FakeOptions(t)...); err != nil {
		t.Fatal(err)
	}
	for _, name := range []string{"teapot.png", "speech.wav", "teapot.webm"} {
		if info, err := os.Stat(filepath.Join(dir, name)); err != nil || info.Size() == 0 {
			t.Errorf("%s: %v", name, err)
		}
	}
}
