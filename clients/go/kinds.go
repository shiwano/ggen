// Code generated from openapi.json by internal/generate. DO NOT EDIT.

package ggen

import "encoding/json"

// The server's error codes.
const (
	CodeInputInvalid     Code = "INPUT_INVALID"
	CodeUnsupported      Code = "UNSUPPORTED"
	CodeModelUnavailable Code = "MODEL_UNAVAILABLE"
	CodeNotFound         Code = "NOT_FOUND"
	CodeJobConflict      Code = "JOB_CONFLICT"
	CodeUnauthorized     Code = "UNAUTHORIZED"
	CodePayloadTooLarge  Code = "PAYLOAD_TOO_LARGE"
	CodeRequestTimeout   Code = "REQUEST_TIMEOUT"
	CodeOutOfMemory      Code = "OUT_OF_MEMORY"
	CodeCancelled        Code = "CANCELLED"
	CodeVersionMismatch  Code = "VERSION_MISMATCH"
	CodeInternal         Code = "INTERNAL"
)

// The input keys of each kind that hold files.
var mediaInputs = map[string][]string{
	"ace_step/audio.generate":          {},
	"anima/image.generate":             {},
	"fibo2/image.edit":                 {"images"},
	"fibo2/image.generate":             {},
	"fish_drama3/audio.speech":         {"audios"},
	"flux3/image.edit":                 {"images"},
	"flux3/image.generate":             {},
	"ideogram4/image.generate":         {},
	"irodori_tts/audio.speech":         {"audios"},
	"kandinsky_imagesr/image.upscale":  {"images"},
	"krea2/image.generate":             {},
	"ltx2/video.generate":              {"images"},
	"minimax_h3_fl2va/video.generate":  {"images"},
	"minimax_h3_image/image.edit":      {"images"},
	"minimax_h3_ref2va/audio.generate": {"audios", "images"},
	"minimax_h3_ref2va/image.generate": {"images"},
	"minimax_h3_ref2va/video.generate": {"audios", "guideAudios", "guideImages", "images", "videos"},
	"minimax_music3/audio.generate":    {},
	"moss_image/image.generate":        {},
	"moss_soundeffect/audio.generate":  {},
	"qwen3_tts/audio.speech":           {"audios"},
	"qwen3_tts_design/audio.speech":    {},
	"qwen_image/image.edit":            {"images"},
	"qwen_image/image.generate":        {},
	"relay_vsr/video.upscale":          {"videos"},
	"seedvr2/video.upscale":            {"videos"},
	"stable_audio/audio.generate":      {},
	"voxcpm2/audio.speech":             {"audios"},
	"yue2/audio.generate":              {},
	"z_image/image.generate":           {},
	"zonos2/audio.speech":              {"audios"},
	"zonos3/audio.speech":              {"audios"},
}

// AceStepAudioGenerate is a request of "ace_step/audio.generate".
type AceStepAudioGenerate struct {
	Inputs     AceStepAudioGenerateInputs     `json:"inputs"`
	Params     AceStepAudioGenerateParams     `json:"params"`
	Formats    AudioFormats                   `json:"formats,omitzero"`
	Components AceStepAudioGenerateComponents `json:"components,omitzero"`
}

// AceStepAudioGenerateInputs are the inputs of "ace_step/audio.generate".
type AceStepAudioGenerateInputs struct {
	Lyrics *string `json:"lyrics,omitempty"`
	Prompt string  `json:"prompt"`
}

// AceStepAudioGenerateParams are the params of "ace_step/audio.generate"; nil takes the default.
type AceStepAudioGenerateParams struct {
	BPM           *int     `json:"bpm,omitempty"`
	CFGScale      *float64 `json:"cfgScale,omitempty"`
	Duration      *float64 `json:"duration,omitempty"`
	Keyscale      *string  `json:"keyscale,omitempty"`
	Language      *string  `json:"language,omitempty"`
	Seed          *int64   `json:"seed,omitempty"`
	Steps         *int     `json:"steps,omitempty"`
	Timesignature *string  `json:"timesignature,omitempty"`
}

// AceStepAudioGenerateComponents are the components of "ace_step/audio.generate"; nil takes the default.
type AceStepAudioGenerateComponents struct {
	Model *Component `json:"model,omitempty"`
}

// AceStepAudioGenerateResult is the result of "ace_step/audio.generate".
type AceStepAudioGenerateResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request AceStepAudioGenerate
}

func (AceStepAudioGenerate) kind() string { return "ace_step/audio.generate" }

func (r AceStepAudioGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (AceStepAudioGenerate) newResult(r *Result) (*AceStepAudioGenerateResult, error) {
	result := &AceStepAudioGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// AnimaImageGenerate is a request of "anima/image.generate".
type AnimaImageGenerate struct {
	Inputs     AnimaImageGenerateInputs     `json:"inputs"`
	Params     AnimaImageGenerateParams     `json:"params"`
	Components AnimaImageGenerateComponents `json:"components,omitzero"`
}

// AnimaImageGenerateInputs are the inputs of "anima/image.generate".
type AnimaImageGenerateInputs struct {
	Height         int     `json:"height"`
	NegativePrompt *string `json:"negativePrompt,omitempty"`
	Prompt         string  `json:"prompt"`
	Width          int     `json:"width"`
}

// AnimaImageGenerateParams are the params of "anima/image.generate"; nil takes the default.
type AnimaImageGenerateParams struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
}

// AnimaImageGenerateComponents are the components of "anima/image.generate"; nil takes the default.
type AnimaImageGenerateComponents struct {
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *Component          `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// AnimaImageGenerateResult is the result of "anima/image.generate".
type AnimaImageGenerateResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request AnimaImageGenerate
}

func (AnimaImageGenerate) kind() string { return "anima/image.generate" }

func (r AnimaImageGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (AnimaImageGenerate) newResult(r *Result) (*AnimaImageGenerateResult, error) {
	result := &AnimaImageGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// Fibo2ImageEdit is a request of "fibo2/image.edit".
type Fibo2ImageEdit struct {
	Inputs     Fibo2ImageEditInputs     `json:"inputs"`
	Params     Fibo2ImageEditParams     `json:"params"`
	Components Fibo2ImageEditComponents `json:"components,omitzero"`
}

// Fibo2ImageEditInputs are the inputs of "fibo2/image.edit".
type Fibo2ImageEditInputs struct {
	Height         int     `json:"height"`
	Images         []Media `json:"images"`
	NegativePrompt *string `json:"negativePrompt,omitempty"`
	Prompt         string  `json:"prompt"`
	Width          int     `json:"width"`
}

// Fibo2ImageEditParams are the params of "fibo2/image.edit"; nil takes the default.
type Fibo2ImageEditParams struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
}

// Fibo2ImageEditComponents are the components of "fibo2/image.edit"; nil takes the default.
type Fibo2ImageEditComponents struct {
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *Component          `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// Fibo2ImageEditResult is the result of "fibo2/image.edit".
type Fibo2ImageEditResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request Fibo2ImageEdit
}

func (Fibo2ImageEdit) kind() string { return "fibo2/image.edit" }

func (r Fibo2ImageEdit) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Fibo2ImageEdit) newResult(r *Result) (*Fibo2ImageEditResult, error) {
	result := &Fibo2ImageEditResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// Fibo2ImageGenerate is a request of "fibo2/image.generate".
type Fibo2ImageGenerate struct {
	Inputs     Fibo2ImageGenerateInputs     `json:"inputs"`
	Params     Fibo2ImageGenerateParams     `json:"params"`
	Components Fibo2ImageGenerateComponents `json:"components,omitzero"`
}

// Fibo2ImageGenerateInputs are the inputs of "fibo2/image.generate".
type Fibo2ImageGenerateInputs struct {
	Height         int     `json:"height"`
	NegativePrompt *string `json:"negativePrompt,omitempty"`
	Prompt         string  `json:"prompt"`
	Width          int     `json:"width"`
}

// Fibo2ImageGenerateParams are the params of "fibo2/image.generate"; nil takes the default.
type Fibo2ImageGenerateParams struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
}

// Fibo2ImageGenerateComponents are the components of "fibo2/image.generate"; nil takes the default.
type Fibo2ImageGenerateComponents struct {
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *Component          `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// Fibo2ImageGenerateResult is the result of "fibo2/image.generate".
type Fibo2ImageGenerateResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request Fibo2ImageGenerate
}

func (Fibo2ImageGenerate) kind() string { return "fibo2/image.generate" }

func (r Fibo2ImageGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Fibo2ImageGenerate) newResult(r *Result) (*Fibo2ImageGenerateResult, error) {
	result := &Fibo2ImageGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// FishDrama3AudioSpeech is a request of "fish_drama3/audio.speech".
type FishDrama3AudioSpeech struct {
	Inputs     FishDrama3AudioSpeechInputs     `json:"inputs"`
	Params     FishDrama3AudioSpeechParams     `json:"params"`
	Formats    AudioFormats                    `json:"formats,omitzero"`
	Components FishDrama3AudioSpeechComponents `json:"components,omitzero"`
}

// FishDrama3AudioSpeechInputs are the inputs of "fish_drama3/audio.speech".
type FishDrama3AudioSpeechInputs struct {
	Audios        []Media `json:"audios,omitempty"`
	Prompt        string  `json:"prompt"`
	ReferenceText *string `json:"referenceText,omitempty"`
}

// FishDrama3AudioSpeechParams are the params of "fish_drama3/audio.speech"; nil takes the default.
type FishDrama3AudioSpeechParams struct {
	MaxFrames         *int   `json:"maxFrames,omitempty"`
	Seed              *int64 `json:"seed,omitempty"`
	ShortenLongPauses *bool  `json:"shortenLongPauses,omitempty"`
}

// FishDrama3AudioSpeechComponents are the components of "fish_drama3/audio.speech"; nil takes the default.
type FishDrama3AudioSpeechComponents struct {
	ASR   *Component `json:"asr,omitempty"`
	Model *Component `json:"model,omitempty"`
}

// FishDrama3AudioSpeechResult is the result of "fish_drama3/audio.speech".
type FishDrama3AudioSpeechResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request FishDrama3AudioSpeech
}

func (FishDrama3AudioSpeech) kind() string { return "fish_drama3/audio.speech" }

func (r FishDrama3AudioSpeech) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (FishDrama3AudioSpeech) newResult(r *Result) (*FishDrama3AudioSpeechResult, error) {
	result := &FishDrama3AudioSpeechResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// Flux3ImageEdit is a request of "flux3/image.edit".
type Flux3ImageEdit struct {
	Inputs     Flux3ImageEditInputs     `json:"inputs"`
	Params     Flux3ImageEditParams     `json:"params"`
	Components Flux3ImageEditComponents `json:"components,omitzero"`
}

// Flux3ImageEditInputs are the inputs of "flux3/image.edit".
type Flux3ImageEditInputs struct {
	Height int     `json:"height"`
	Images []Media `json:"images"`
	Prompt string  `json:"prompt"`
	Width  int     `json:"width"`
}

// Flux3ImageEditParams are the params of "flux3/image.edit"; nil takes the default.
type Flux3ImageEditParams struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
}

// Flux3ImageEditComponents are the components of "flux3/image.edit"; nil takes the default.
type Flux3ImageEditComponents struct {
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *Component          `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// Flux3ImageEditResult is the result of "flux3/image.edit".
type Flux3ImageEditResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request Flux3ImageEdit
}

func (Flux3ImageEdit) kind() string { return "flux3/image.edit" }

func (r Flux3ImageEdit) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Flux3ImageEdit) newResult(r *Result) (*Flux3ImageEditResult, error) {
	result := &Flux3ImageEditResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// Flux3ImageGenerate is a request of "flux3/image.generate".
type Flux3ImageGenerate struct {
	Inputs     Flux3ImageGenerateInputs     `json:"inputs"`
	Params     Flux3ImageGenerateParams     `json:"params"`
	Components Flux3ImageGenerateComponents `json:"components,omitzero"`
}

// Flux3ImageGenerateInputs are the inputs of "flux3/image.generate".
type Flux3ImageGenerateInputs struct {
	Height int    `json:"height"`
	Prompt string `json:"prompt"`
	Width  int    `json:"width"`
}

// Flux3ImageGenerateParams are the params of "flux3/image.generate"; nil takes the default.
type Flux3ImageGenerateParams struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
}

// Flux3ImageGenerateComponents are the components of "flux3/image.generate"; nil takes the default.
type Flux3ImageGenerateComponents struct {
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *Component          `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// Flux3ImageGenerateResult is the result of "flux3/image.generate".
type Flux3ImageGenerateResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request Flux3ImageGenerate
}

func (Flux3ImageGenerate) kind() string { return "flux3/image.generate" }

func (r Flux3ImageGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Flux3ImageGenerate) newResult(r *Result) (*Flux3ImageGenerateResult, error) {
	result := &Flux3ImageGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// Ideogram4ImageGenerate is a request of "ideogram4/image.generate".
type Ideogram4ImageGenerate struct {
	Inputs     Ideogram4ImageGenerateInputs     `json:"inputs"`
	Params     Ideogram4ImageGenerateParams     `json:"params"`
	Components Ideogram4ImageGenerateComponents `json:"components,omitzero"`
}

// Ideogram4ImageGenerateInputs are the inputs of "ideogram4/image.generate".
type Ideogram4ImageGenerateInputs struct {
	Height int    `json:"height"`
	Prompt string `json:"prompt"`
	Width  int    `json:"width"`
}

// Ideogram4ImageGenerateParams are the params of "ideogram4/image.generate"; nil takes the default.
type Ideogram4ImageGenerateParams struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
}

// Ideogram4ImageGenerateComponents are the components of "ideogram4/image.generate"; nil takes the default.
type Ideogram4ImageGenerateComponents struct {
	DiffusionModel       *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM                  *Component          `json:"llm,omitempty"`
	UncondDiffusionModel *Component          `json:"uncondDiffusionModel,omitempty"`
	VAE                  *Component          `json:"vae,omitempty"`
}

// Ideogram4ImageGenerateResult is the result of "ideogram4/image.generate".
type Ideogram4ImageGenerateResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request Ideogram4ImageGenerate
}

func (Ideogram4ImageGenerate) kind() string { return "ideogram4/image.generate" }

func (r Ideogram4ImageGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Ideogram4ImageGenerate) newResult(r *Result) (*Ideogram4ImageGenerateResult, error) {
	result := &Ideogram4ImageGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// IrodoriTtsAudioSpeech is a request of "irodori_tts/audio.speech".
type IrodoriTtsAudioSpeech struct {
	Inputs     IrodoriTtsAudioSpeechInputs     `json:"inputs"`
	Params     IrodoriTtsAudioSpeechParams     `json:"params"`
	Formats    AudioFormats                    `json:"formats,omitzero"`
	Components IrodoriTtsAudioSpeechComponents `json:"components,omitzero"`
}

// IrodoriTtsAudioSpeechInputs are the inputs of "irodori_tts/audio.speech".
type IrodoriTtsAudioSpeechInputs struct {
	Audios   []Media `json:"audios,omitempty"`
	Instruct *string `json:"instruct,omitempty"`
	Prompt   string  `json:"prompt"`
}

// IrodoriTtsAudioSpeechParams are the params of "irodori_tts/audio.speech"; nil takes the default.
type IrodoriTtsAudioSpeechParams struct {
	Seed  *int64 `json:"seed,omitempty"`
	Steps *int   `json:"steps,omitempty"`
}

// IrodoriTtsAudioSpeechComponents are the components of "irodori_tts/audio.speech"; nil takes the default.
type IrodoriTtsAudioSpeechComponents struct {
	Model *Component `json:"model,omitempty"`
}

// IrodoriTtsAudioSpeechResult is the result of "irodori_tts/audio.speech".
type IrodoriTtsAudioSpeechResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request IrodoriTtsAudioSpeech
}

func (IrodoriTtsAudioSpeech) kind() string { return "irodori_tts/audio.speech" }

func (r IrodoriTtsAudioSpeech) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (IrodoriTtsAudioSpeech) newResult(r *Result) (*IrodoriTtsAudioSpeechResult, error) {
	result := &IrodoriTtsAudioSpeechResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// KandinskyImagesrImageUpscale is a request of "kandinsky_imagesr/image.upscale".
type KandinskyImagesrImageUpscale struct {
	Inputs     KandinskyImagesrImageUpscaleInputs     `json:"inputs"`
	Params     KandinskyImagesrImageUpscaleParams     `json:"params"`
	Components KandinskyImagesrImageUpscaleComponents `json:"components,omitzero"`
}

// KandinskyImagesrImageUpscaleInputs are the inputs of "kandinsky_imagesr/image.upscale".
type KandinskyImagesrImageUpscaleInputs struct {
	Images []Media `json:"images"`
}

// KandinskyImagesrImageUpscaleParams are the params of "kandinsky_imagesr/image.upscale"; nil takes the default.
type KandinskyImagesrImageUpscaleParams struct {
	Scale *int `json:"scale,omitempty"`
}

// KandinskyImagesrImageUpscaleComponents are the components of "kandinsky_imagesr/image.upscale"; nil takes the default.
type KandinskyImagesrImageUpscaleComponents struct {
	DiffusionModel *Component `json:"diffusionModel,omitempty"`
	VAE            *Component `json:"vae,omitempty"`
}

// KandinskyImagesrImageUpscaleResult is the result of "kandinsky_imagesr/image.upscale".
type KandinskyImagesrImageUpscaleResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request KandinskyImagesrImageUpscale
}

func (KandinskyImagesrImageUpscale) kind() string { return "kandinsky_imagesr/image.upscale" }

func (r KandinskyImagesrImageUpscale) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (KandinskyImagesrImageUpscale) newResult(r *Result) (*KandinskyImagesrImageUpscaleResult, error) {
	result := &KandinskyImagesrImageUpscaleResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// Krea2ImageGenerate is a request of "krea2/image.generate".
type Krea2ImageGenerate struct {
	Inputs     Krea2ImageGenerateInputs     `json:"inputs"`
	Params     Krea2ImageGenerateParams     `json:"params"`
	Components Krea2ImageGenerateComponents `json:"components,omitzero"`
}

// Krea2ImageGenerateInputs are the inputs of "krea2/image.generate".
type Krea2ImageGenerateInputs struct {
	Height int    `json:"height"`
	Prompt string `json:"prompt"`
	Width  int    `json:"width"`
}

// Krea2ImageGenerateParams are the params of "krea2/image.generate"; nil takes the default.
type Krea2ImageGenerateParams struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
}

// Krea2ImageGenerateComponents are the components of "krea2/image.generate"; nil takes the default.
type Krea2ImageGenerateComponents struct {
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *Component          `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// Krea2ImageGenerateResult is the result of "krea2/image.generate".
type Krea2ImageGenerateResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request Krea2ImageGenerate
}

func (Krea2ImageGenerate) kind() string { return "krea2/image.generate" }

func (r Krea2ImageGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Krea2ImageGenerate) newResult(r *Result) (*Krea2ImageGenerateResult, error) {
	result := &Krea2ImageGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// Ltx2VideoGenerate is a request of "ltx2/video.generate".
type Ltx2VideoGenerate struct {
	Inputs     Ltx2VideoGenerateInputs     `json:"inputs"`
	Params     Ltx2VideoGenerateParams     `json:"params"`
	Formats    VideoFormats                `json:"formats,omitzero"`
	Components Ltx2VideoGenerateComponents `json:"components,omitzero"`
}

// Ltx2VideoGenerateInputs are the inputs of "ltx2/video.generate".
type Ltx2VideoGenerateInputs struct {
	Height         int     `json:"height"`
	Images         []Media `json:"images,omitempty"`
	NegativePrompt *string `json:"negativePrompt,omitempty"`
	Prompt         string  `json:"prompt"`
	Width          int     `json:"width"`
}

// Ltx2VideoGenerateParams are the params of "ltx2/video.generate"; nil takes the default.
type Ltx2VideoGenerateParams struct {
	CFGScale      *float64 `json:"cfgScale,omitempty"`
	FPS           *int     `json:"fps,omitempty"`
	ImageStrength *float64 `json:"imageStrength,omitempty"`
	Length        *int     `json:"length,omitempty"`
	Sampler       *string  `json:"sampler,omitempty"`
	Scheduler     *string  `json:"scheduler,omitempty"`
	Seed          *int64   `json:"seed,omitempty"`
	Steps         *int     `json:"steps,omitempty"`
}

// Ltx2VideoGenerateComponents are the components of "ltx2/video.generate"; nil takes the default.
type Ltx2VideoGenerateComponents struct {
	AudioVAE             *Component          `json:"audioVae,omitempty"`
	DiffusionModel       *ComponentWithLoras `json:"diffusionModel,omitempty"`
	EmbeddingsConnectors *Component          `json:"embeddingsConnectors,omitempty"`
	LLM                  *Component          `json:"llm,omitempty"`
	VAE                  *Component          `json:"vae,omitempty"`
}

// Ltx2VideoGenerateResult is the result of "ltx2/video.generate". With Formats.Video "png" it has the frame outputs, else the others.
type Ltx2VideoGenerateResult struct {
	Audio  *Audio
	Frames *Images
	Video  *Video
	// Request is the request as run, with defaults and the seed filled in.
	Request Ltx2VideoGenerate
}

func (Ltx2VideoGenerate) kind() string { return "ltx2/video.generate" }

func (r Ltx2VideoGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Ltx2VideoGenerate) newResult(r *Result) (*Ltx2VideoGenerateResult, error) {
	result := &Ltx2VideoGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	result.Frames, _ = r.Outputs["frames"].(*Images)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// MinimaxH3Fl2vaVideoGenerate is a request of "minimax_h3_fl2va/video.generate".
type MinimaxH3Fl2vaVideoGenerate struct {
	Inputs     MinimaxH3Fl2vaVideoGenerateInputs     `json:"inputs"`
	Params     MinimaxH3Fl2vaVideoGenerateParams     `json:"params"`
	Formats    VideoFormats                          `json:"formats,omitzero"`
	Components MinimaxH3Fl2vaVideoGenerateComponents `json:"components,omitzero"`
}

// MinimaxH3Fl2vaVideoGenerateInputs are the inputs of "minimax_h3_fl2va/video.generate".
type MinimaxH3Fl2vaVideoGenerateInputs struct {
	Height int     `json:"height"`
	Images []Media `json:"images,omitempty"`
	Prompt string  `json:"prompt"`
	Width  int     `json:"width"`
}

// MinimaxH3Fl2vaVideoGenerateParams are the params of "minimax_h3_fl2va/video.generate"; nil takes the default.
type MinimaxH3Fl2vaVideoGenerateParams struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	FPS       *int     `json:"fps,omitempty"`
	Length    *int     `json:"length,omitempty"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
}

// MinimaxH3Fl2vaVideoGenerateComponents are the components of "minimax_h3_fl2va/video.generate"; nil takes the default.
type MinimaxH3Fl2vaVideoGenerateComponents struct {
	AudioVAE       *Component          `json:"audioVae,omitempty"`
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *ComponentWithLoras `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// MinimaxH3Fl2vaVideoGenerateResult is the result of "minimax_h3_fl2va/video.generate". With Formats.Video "png" it has the frame outputs, else the others.
type MinimaxH3Fl2vaVideoGenerateResult struct {
	Audio  *Audio
	Frames *Images
	Video  *Video
	// Request is the request as run, with defaults and the seed filled in.
	Request MinimaxH3Fl2vaVideoGenerate
}

func (MinimaxH3Fl2vaVideoGenerate) kind() string { return "minimax_h3_fl2va/video.generate" }

func (r MinimaxH3Fl2vaVideoGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (MinimaxH3Fl2vaVideoGenerate) newResult(r *Result) (*MinimaxH3Fl2vaVideoGenerateResult, error) {
	result := &MinimaxH3Fl2vaVideoGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	result.Frames, _ = r.Outputs["frames"].(*Images)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// MinimaxH3ImageImageEdit is a request of "minimax_h3_image/image.edit".
type MinimaxH3ImageImageEdit struct {
	Inputs     MinimaxH3ImageImageEditInputs     `json:"inputs"`
	Params     MinimaxH3ImageImageEditParams     `json:"params"`
	Components MinimaxH3ImageImageEditComponents `json:"components,omitzero"`
}

// MinimaxH3ImageImageEditInputs are the inputs of "minimax_h3_image/image.edit".
type MinimaxH3ImageImageEditInputs struct {
	Height int     `json:"height"`
	Images []Media `json:"images"`
	Prompt string  `json:"prompt"`
	Width  int     `json:"width"`
}

// MinimaxH3ImageImageEditParams are the params of "minimax_h3_image/image.edit"; nil takes the default.
type MinimaxH3ImageImageEditParams struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
}

// MinimaxH3ImageImageEditComponents are the components of "minimax_h3_image/image.edit"; nil takes the default.
type MinimaxH3ImageImageEditComponents struct {
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *Component          `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// MinimaxH3ImageImageEditResult is the result of "minimax_h3_image/image.edit".
type MinimaxH3ImageImageEditResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request MinimaxH3ImageImageEdit
}

func (MinimaxH3ImageImageEdit) kind() string { return "minimax_h3_image/image.edit" }

func (r MinimaxH3ImageImageEdit) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (MinimaxH3ImageImageEdit) newResult(r *Result) (*MinimaxH3ImageImageEditResult, error) {
	result := &MinimaxH3ImageImageEditResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// MinimaxH3Ref2vaAudioGenerate is a request of "minimax_h3_ref2va/audio.generate".
type MinimaxH3Ref2vaAudioGenerate struct {
	Inputs     MinimaxH3Ref2vaAudioGenerateInputs     `json:"inputs"`
	Params     MinimaxH3Ref2vaAudioGenerateParams     `json:"params"`
	Formats    AudioFormats                           `json:"formats,omitzero"`
	Components MinimaxH3Ref2vaAudioGenerateComponents `json:"components,omitzero"`
}

// MinimaxH3Ref2vaAudioGenerateInputs are the inputs of "minimax_h3_ref2va/audio.generate".
type MinimaxH3Ref2vaAudioGenerateInputs struct {
	Audios []Media `json:"audios,omitempty"`
	Height int     `json:"height"`
	Images []Media `json:"images,omitempty"`
	Prompt string  `json:"prompt"`
	Width  int     `json:"width"`
}

// MinimaxH3Ref2vaAudioGenerateParams are the params of "minimax_h3_ref2va/audio.generate"; nil takes the default.
type MinimaxH3Ref2vaAudioGenerateParams struct {
	CFGScale     *float64 `json:"cfgScale,omitempty"`
	Length       *int     `json:"length,omitempty"`
	RefImageSize *string  `json:"refImageSize,omitempty"`
	Sampler      *string  `json:"sampler,omitempty"`
	Scheduler    *string  `json:"scheduler,omitempty"`
	Seed         *int64   `json:"seed,omitempty"`
	Steps        *int     `json:"steps,omitempty"`
}

// MinimaxH3Ref2vaAudioGenerateComponents are the components of "minimax_h3_ref2va/audio.generate"; nil takes the default.
type MinimaxH3Ref2vaAudioGenerateComponents struct {
	AudioVAE       *Component `json:"audioVae,omitempty"`
	DiffusionModel *Component `json:"diffusionModel,omitempty"`
	LLM            *Component `json:"llm,omitempty"`
	VAE            *Component `json:"vae,omitempty"`
}

// MinimaxH3Ref2vaAudioGenerateResult is the result of "minimax_h3_ref2va/audio.generate".
type MinimaxH3Ref2vaAudioGenerateResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request MinimaxH3Ref2vaAudioGenerate
}

func (MinimaxH3Ref2vaAudioGenerate) kind() string { return "minimax_h3_ref2va/audio.generate" }

func (r MinimaxH3Ref2vaAudioGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (MinimaxH3Ref2vaAudioGenerate) newResult(r *Result) (*MinimaxH3Ref2vaAudioGenerateResult, error) {
	result := &MinimaxH3Ref2vaAudioGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// MinimaxH3Ref2vaImageGenerate is a request of "minimax_h3_ref2va/image.generate".
type MinimaxH3Ref2vaImageGenerate struct {
	Inputs     MinimaxH3Ref2vaImageGenerateInputs     `json:"inputs"`
	Params     MinimaxH3Ref2vaImageGenerateParams     `json:"params"`
	Components MinimaxH3Ref2vaImageGenerateComponents `json:"components,omitzero"`
}

// MinimaxH3Ref2vaImageGenerateInputs are the inputs of "minimax_h3_ref2va/image.generate".
type MinimaxH3Ref2vaImageGenerateInputs struct {
	Height int     `json:"height"`
	Images []Media `json:"images"`
	Prompt string  `json:"prompt"`
	Width  int     `json:"width"`
}

// MinimaxH3Ref2vaImageGenerateParams are the params of "minimax_h3_ref2va/image.generate"; nil takes the default.
type MinimaxH3Ref2vaImageGenerateParams struct {
	CFGScale     *float64 `json:"cfgScale,omitempty"`
	FrameIndex   *int64   `json:"frameIndex,omitempty"`
	Length       *int     `json:"length,omitempty"`
	RefImageSize *string  `json:"refImageSize,omitempty"`
	Sampler      *string  `json:"sampler,omitempty"`
	Scheduler    *string  `json:"scheduler,omitempty"`
	Seed         *int64   `json:"seed,omitempty"`
	Steps        *int     `json:"steps,omitempty"`
}

// MinimaxH3Ref2vaImageGenerateComponents are the components of "minimax_h3_ref2va/image.generate"; nil takes the default.
type MinimaxH3Ref2vaImageGenerateComponents struct {
	AudioVAE       *Component `json:"audioVae,omitempty"`
	DiffusionModel *Component `json:"diffusionModel,omitempty"`
	LLM            *Component `json:"llm,omitempty"`
	VAE            *Component `json:"vae,omitempty"`
}

// MinimaxH3Ref2vaImageGenerateResult is the result of "minimax_h3_ref2va/image.generate".
type MinimaxH3Ref2vaImageGenerateResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request MinimaxH3Ref2vaImageGenerate
}

func (MinimaxH3Ref2vaImageGenerate) kind() string { return "minimax_h3_ref2va/image.generate" }

func (r MinimaxH3Ref2vaImageGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (MinimaxH3Ref2vaImageGenerate) newResult(r *Result) (*MinimaxH3Ref2vaImageGenerateResult, error) {
	result := &MinimaxH3Ref2vaImageGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// MinimaxH3Ref2vaVideoGenerate is a request of "minimax_h3_ref2va/video.generate".
type MinimaxH3Ref2vaVideoGenerate struct {
	Inputs     MinimaxH3Ref2vaVideoGenerateInputs     `json:"inputs"`
	Params     MinimaxH3Ref2vaVideoGenerateParams     `json:"params"`
	Formats    VideoFormats                           `json:"formats,omitzero"`
	Components MinimaxH3Ref2vaVideoGenerateComponents `json:"components,omitzero"`
}

// MinimaxH3Ref2vaVideoGenerateInputs are the inputs of "minimax_h3_ref2va/video.generate".
type MinimaxH3Ref2vaVideoGenerateInputs struct {
	Audios      []Media      `json:"audios,omitempty"`
	GuideAudios []GuideMedia `json:"guideAudios,omitempty"`
	GuideImages []GuideMedia `json:"guideImages,omitempty"`
	Height      int          `json:"height"`
	Images      []Media      `json:"images,omitempty"`
	Prompt      string       `json:"prompt"`
	Videos      []VideoInput `json:"videos,omitempty"`
	Width       int          `json:"width"`
}

// MinimaxH3Ref2vaVideoGenerateParams are the params of "minimax_h3_ref2va/video.generate"; nil takes the default.
type MinimaxH3Ref2vaVideoGenerateParams struct {
	CFGScale     *float64 `json:"cfgScale,omitempty"`
	FPS          *int     `json:"fps,omitempty"`
	Length       *int     `json:"length,omitempty"`
	RefImageSize *string  `json:"refImageSize,omitempty"`
	Sampler      *string  `json:"sampler,omitempty"`
	Scheduler    *string  `json:"scheduler,omitempty"`
	Seed         *int64   `json:"seed,omitempty"`
	Steps        *int     `json:"steps,omitempty"`
}

// MinimaxH3Ref2vaVideoGenerateComponents are the components of "minimax_h3_ref2va/video.generate"; nil takes the default.
type MinimaxH3Ref2vaVideoGenerateComponents struct {
	AudioVAE       *Component          `json:"audioVae,omitempty"`
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *ComponentWithLoras `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// MinimaxH3Ref2vaVideoGenerateResult is the result of "minimax_h3_ref2va/video.generate". With Formats.Video "png" it has the frame outputs, else the others.
type MinimaxH3Ref2vaVideoGenerateResult struct {
	Audio  *Audio
	Frames *Images
	Video  *Video
	// Request is the request as run, with defaults and the seed filled in.
	Request MinimaxH3Ref2vaVideoGenerate
}

func (MinimaxH3Ref2vaVideoGenerate) kind() string { return "minimax_h3_ref2va/video.generate" }

func (r MinimaxH3Ref2vaVideoGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (MinimaxH3Ref2vaVideoGenerate) newResult(r *Result) (*MinimaxH3Ref2vaVideoGenerateResult, error) {
	result := &MinimaxH3Ref2vaVideoGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	result.Frames, _ = r.Outputs["frames"].(*Images)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// MinimaxMusic3AudioGenerate is a request of "minimax_music3/audio.generate".
type MinimaxMusic3AudioGenerate struct {
	Inputs     MinimaxMusic3AudioGenerateInputs     `json:"inputs"`
	Params     MinimaxMusic3AudioGenerateParams     `json:"params"`
	Formats    AudioFormats                         `json:"formats,omitzero"`
	Components MinimaxMusic3AudioGenerateComponents `json:"components,omitzero"`
}

// MinimaxMusic3AudioGenerateInputs are the inputs of "minimax_music3/audio.generate".
type MinimaxMusic3AudioGenerateInputs struct {
	Lyrics string `json:"lyrics"`
	Prompt string `json:"prompt"`
}

// MinimaxMusic3AudioGenerateParams are the params of "minimax_music3/audio.generate"; nil takes the default.
type MinimaxMusic3AudioGenerateParams struct {
	Duration *float64 `json:"duration,omitempty"`
	Seed     *int64   `json:"seed,omitempty"`
	Steps    *int     `json:"steps,omitempty"`
}

// MinimaxMusic3AudioGenerateComponents are the components of "minimax_music3/audio.generate"; nil takes the default.
type MinimaxMusic3AudioGenerateComponents struct {
	ConditionEncoder       *Component `json:"conditionEncoder,omitempty"`
	ConditionEncoderConfig *Component `json:"conditionEncoderConfig,omitempty"`
	Config                 *Component `json:"config,omitempty"`
	LanguageModelConfig    *Component `json:"languageModelConfig,omitempty"`
	Model                  *Component `json:"model,omitempty"`
	RVQDepthDecoder        *Component `json:"rvqDepthDecoder,omitempty"`
	RVQDepthDecoderConfig  *Component `json:"rvqDepthDecoderConfig,omitempty"`
	Tokenizer              *Component `json:"tokenizer,omitempty"`
	TokenizerConfig        *Component `json:"tokenizerConfig,omitempty"`
	Transformer            *Component `json:"transformer,omitempty"`
	TransformerConfig      *Component `json:"transformerConfig,omitempty"`
	Vocoder                *Component `json:"vocoder,omitempty"`
	VocoderConfig          *Component `json:"vocoderConfig,omitempty"`
}

// MinimaxMusic3AudioGenerateResult is the result of "minimax_music3/audio.generate".
type MinimaxMusic3AudioGenerateResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request MinimaxMusic3AudioGenerate
}

func (MinimaxMusic3AudioGenerate) kind() string { return "minimax_music3/audio.generate" }

func (r MinimaxMusic3AudioGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (MinimaxMusic3AudioGenerate) newResult(r *Result) (*MinimaxMusic3AudioGenerateResult, error) {
	result := &MinimaxMusic3AudioGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// MossImageImageGenerate is a request of "moss_image/image.generate".
type MossImageImageGenerate struct {
	Inputs     MossImageImageGenerateInputs     `json:"inputs"`
	Params     MossImageImageGenerateParams     `json:"params"`
	Components MossImageImageGenerateComponents `json:"components,omitzero"`
}

// MossImageImageGenerateInputs are the inputs of "moss_image/image.generate".
type MossImageImageGenerateInputs struct {
	Height         int     `json:"height"`
	NegativePrompt *string `json:"negativePrompt,omitempty"`
	Prompt         string  `json:"prompt"`
	Width          int     `json:"width"`
}

// MossImageImageGenerateParams are the params of "moss_image/image.generate"; nil takes the default.
type MossImageImageGenerateParams struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
}

// MossImageImageGenerateComponents are the components of "moss_image/image.generate"; nil takes the default.
type MossImageImageGenerateComponents struct {
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *Component          `json:"llm,omitempty"`
	Tokenizer      *Component          `json:"tokenizer,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// MossImageImageGenerateResult is the result of "moss_image/image.generate".
type MossImageImageGenerateResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request MossImageImageGenerate
}

func (MossImageImageGenerate) kind() string { return "moss_image/image.generate" }

func (r MossImageImageGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (MossImageImageGenerate) newResult(r *Result) (*MossImageImageGenerateResult, error) {
	result := &MossImageImageGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// MossSoundeffectAudioGenerate is a request of "moss_soundeffect/audio.generate".
type MossSoundeffectAudioGenerate struct {
	Inputs     MossSoundeffectAudioGenerateInputs     `json:"inputs"`
	Params     MossSoundeffectAudioGenerateParams     `json:"params"`
	Formats    AudioFormats                           `json:"formats,omitzero"`
	Components MossSoundeffectAudioGenerateComponents `json:"components,omitzero"`
}

// MossSoundeffectAudioGenerateInputs are the inputs of "moss_soundeffect/audio.generate".
type MossSoundeffectAudioGenerateInputs struct {
	NegativePrompt *string `json:"negativePrompt,omitempty"`
	Prompt         string  `json:"prompt"`
}

// MossSoundeffectAudioGenerateParams are the params of "moss_soundeffect/audio.generate"; nil takes the default.
type MossSoundeffectAudioGenerateParams struct {
	CFGScale *float64 `json:"cfgScale,omitempty"`
	Duration *float64 `json:"duration,omitempty"`
	Seed     *int64   `json:"seed,omitempty"`
	Steps    *int     `json:"steps,omitempty"`
}

// MossSoundeffectAudioGenerateComponents are the components of "moss_soundeffect/audio.generate"; nil takes the default.
type MossSoundeffectAudioGenerateComponents struct {
	Model *Component `json:"model,omitempty"`
}

// MossSoundeffectAudioGenerateResult is the result of "moss_soundeffect/audio.generate".
type MossSoundeffectAudioGenerateResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request MossSoundeffectAudioGenerate
}

func (MossSoundeffectAudioGenerate) kind() string { return "moss_soundeffect/audio.generate" }

func (r MossSoundeffectAudioGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (MossSoundeffectAudioGenerate) newResult(r *Result) (*MossSoundeffectAudioGenerateResult, error) {
	result := &MossSoundeffectAudioGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// Qwen3TtsAudioSpeech is a request of "qwen3_tts/audio.speech".
type Qwen3TtsAudioSpeech struct {
	Inputs     Qwen3TtsAudioSpeechInputs     `json:"inputs"`
	Params     Qwen3TtsAudioSpeechParams     `json:"params"`
	Formats    AudioFormats                  `json:"formats,omitzero"`
	Components Qwen3TtsAudioSpeechComponents `json:"components,omitzero"`
}

// Qwen3TtsAudioSpeechInputs are the inputs of "qwen3_tts/audio.speech".
type Qwen3TtsAudioSpeechInputs struct {
	Audios        []Media `json:"audios"`
	Prompt        string  `json:"prompt"`
	ReferenceText *string `json:"referenceText,omitempty"`
}

// Qwen3TtsAudioSpeechParams are the params of "qwen3_tts/audio.speech"; nil takes the default.
type Qwen3TtsAudioSpeechParams struct {
	Language  *string `json:"language,omitempty"`
	MaxTokens *int    `json:"maxTokens,omitempty"`
	Seed      *int64  `json:"seed,omitempty"`
}

// Qwen3TtsAudioSpeechComponents are the components of "qwen3_tts/audio.speech"; nil takes the default.
type Qwen3TtsAudioSpeechComponents struct {
	ASR   *Component `json:"asr,omitempty"`
	Model *Component `json:"model,omitempty"`
}

// Qwen3TtsAudioSpeechResult is the result of "qwen3_tts/audio.speech".
type Qwen3TtsAudioSpeechResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request Qwen3TtsAudioSpeech
}

func (Qwen3TtsAudioSpeech) kind() string { return "qwen3_tts/audio.speech" }

func (r Qwen3TtsAudioSpeech) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Qwen3TtsAudioSpeech) newResult(r *Result) (*Qwen3TtsAudioSpeechResult, error) {
	result := &Qwen3TtsAudioSpeechResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// Qwen3TtsDesignAudioSpeech is a request of "qwen3_tts_design/audio.speech".
type Qwen3TtsDesignAudioSpeech struct {
	Inputs     Qwen3TtsDesignAudioSpeechInputs     `json:"inputs"`
	Params     Qwen3TtsDesignAudioSpeechParams     `json:"params"`
	Formats    AudioFormats                        `json:"formats,omitzero"`
	Components Qwen3TtsDesignAudioSpeechComponents `json:"components,omitzero"`
}

// Qwen3TtsDesignAudioSpeechInputs are the inputs of "qwen3_tts_design/audio.speech".
type Qwen3TtsDesignAudioSpeechInputs struct {
	Instruct string `json:"instruct"`
	Prompt   string `json:"prompt"`
}

// Qwen3TtsDesignAudioSpeechParams are the params of "qwen3_tts_design/audio.speech"; nil takes the default.
type Qwen3TtsDesignAudioSpeechParams struct {
	Language  *string `json:"language,omitempty"`
	MaxTokens *int    `json:"maxTokens,omitempty"`
	Seed      *int64  `json:"seed,omitempty"`
}

// Qwen3TtsDesignAudioSpeechComponents are the components of "qwen3_tts_design/audio.speech"; nil takes the default.
type Qwen3TtsDesignAudioSpeechComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Qwen3TtsDesignAudioSpeechResult is the result of "qwen3_tts_design/audio.speech".
type Qwen3TtsDesignAudioSpeechResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request Qwen3TtsDesignAudioSpeech
}

func (Qwen3TtsDesignAudioSpeech) kind() string { return "qwen3_tts_design/audio.speech" }

func (r Qwen3TtsDesignAudioSpeech) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Qwen3TtsDesignAudioSpeech) newResult(r *Result) (*Qwen3TtsDesignAudioSpeechResult, error) {
	result := &Qwen3TtsDesignAudioSpeechResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// QwenImageImageEdit is a request of "qwen_image/image.edit".
type QwenImageImageEdit struct {
	Inputs     QwenImageImageEditInputs     `json:"inputs"`
	Params     QwenImageImageEditParams     `json:"params"`
	Components QwenImageImageEditComponents `json:"components,omitzero"`
}

// QwenImageImageEditInputs are the inputs of "qwen_image/image.edit".
type QwenImageImageEditInputs struct {
	Height         int     `json:"height"`
	Images         []Media `json:"images"`
	NegativePrompt *string `json:"negativePrompt,omitempty"`
	Prompt         string  `json:"prompt"`
	Width          int     `json:"width"`
}

// QwenImageImageEditParams are the params of "qwen_image/image.edit"; nil takes the default.
type QwenImageImageEditParams struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
}

// QwenImageImageEditComponents are the components of "qwen_image/image.edit"; nil takes the default.
type QwenImageImageEditComponents struct {
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *Component          `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// QwenImageImageEditResult is the result of "qwen_image/image.edit".
type QwenImageImageEditResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request QwenImageImageEdit
}

func (QwenImageImageEdit) kind() string { return "qwen_image/image.edit" }

func (r QwenImageImageEdit) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (QwenImageImageEdit) newResult(r *Result) (*QwenImageImageEditResult, error) {
	result := &QwenImageImageEditResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// QwenImageImageGenerate is a request of "qwen_image/image.generate".
type QwenImageImageGenerate struct {
	Inputs     QwenImageImageGenerateInputs     `json:"inputs"`
	Params     QwenImageImageGenerateParams     `json:"params"`
	Components QwenImageImageGenerateComponents `json:"components,omitzero"`
}

// QwenImageImageGenerateInputs are the inputs of "qwen_image/image.generate".
type QwenImageImageGenerateInputs struct {
	Height         int     `json:"height"`
	NegativePrompt *string `json:"negativePrompt,omitempty"`
	Prompt         string  `json:"prompt"`
	Width          int     `json:"width"`
}

// QwenImageImageGenerateParams are the params of "qwen_image/image.generate"; nil takes the default.
type QwenImageImageGenerateParams struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
}

// QwenImageImageGenerateComponents are the components of "qwen_image/image.generate"; nil takes the default.
type QwenImageImageGenerateComponents struct {
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *Component          `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// QwenImageImageGenerateResult is the result of "qwen_image/image.generate".
type QwenImageImageGenerateResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request QwenImageImageGenerate
}

func (QwenImageImageGenerate) kind() string { return "qwen_image/image.generate" }

func (r QwenImageImageGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (QwenImageImageGenerate) newResult(r *Result) (*QwenImageImageGenerateResult, error) {
	result := &QwenImageImageGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// RelayVsrVideoUpscale is a request of "relay_vsr/video.upscale".
type RelayVsrVideoUpscale struct {
	Inputs     RelayVsrVideoUpscaleInputs     `json:"inputs"`
	Params     RelayVsrVideoUpscaleParams     `json:"params"`
	Formats    VideoFormats                   `json:"formats,omitzero"`
	Components RelayVsrVideoUpscaleComponents `json:"components,omitzero"`
}

// RelayVsrVideoUpscaleInputs are the inputs of "relay_vsr/video.upscale".
type RelayVsrVideoUpscaleInputs struct {
	Videos []VideoInput `json:"videos"`
}

// RelayVsrVideoUpscaleParams are the params of "relay_vsr/video.upscale"; nil takes the default.
type RelayVsrVideoUpscaleParams struct {
	Scale      *int   `json:"scale,omitempty"`
	Seed       *int64 `json:"seed,omitempty"`
	WindowSize *int   `json:"windowSize,omitempty"`
}

// RelayVsrVideoUpscaleComponents are the components of "relay_vsr/video.upscale"; nil takes the default.
type RelayVsrVideoUpscaleComponents struct {
	DiffusionModel *Component `json:"diffusionModel,omitempty"`
	VAE            *Component `json:"vae,omitempty"`
}

// RelayVsrVideoUpscaleResult is the result of "relay_vsr/video.upscale". With Formats.Video "png" it has the frame outputs, else the others.
type RelayVsrVideoUpscaleResult struct {
	Audio  *Audio
	Frames *Images
	Video  *Video
	// Request is the request as run, with defaults and the seed filled in.
	Request RelayVsrVideoUpscale
}

func (RelayVsrVideoUpscale) kind() string { return "relay_vsr/video.upscale" }

func (r RelayVsrVideoUpscale) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (RelayVsrVideoUpscale) newResult(r *Result) (*RelayVsrVideoUpscaleResult, error) {
	result := &RelayVsrVideoUpscaleResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	result.Frames, _ = r.Outputs["frames"].(*Images)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// Seedvr2VideoUpscale is a request of "seedvr2/video.upscale".
type Seedvr2VideoUpscale struct {
	Inputs     Seedvr2VideoUpscaleInputs     `json:"inputs"`
	Params     Seedvr2VideoUpscaleParams     `json:"params"`
	Formats    VideoFormats                  `json:"formats,omitzero"`
	Components Seedvr2VideoUpscaleComponents `json:"components,omitzero"`
}

// Seedvr2VideoUpscaleInputs are the inputs of "seedvr2/video.upscale".
type Seedvr2VideoUpscaleInputs struct {
	Videos []VideoInput `json:"videos"`
}

// Seedvr2VideoUpscaleParams are the params of "seedvr2/video.upscale"; nil takes the default.
type Seedvr2VideoUpscaleParams struct {
	Resolution        *int   `json:"resolution,omitempty"`
	Seed              *int64 `json:"seed,omitempty"`
	TemporalChunkSize *int   `json:"temporalChunkSize,omitempty"`
}

// Seedvr2VideoUpscaleComponents are the components of "seedvr2/video.upscale"; nil takes the default.
type Seedvr2VideoUpscaleComponents struct {
	DiffusionModel *Component `json:"diffusionModel,omitempty"`
	VAE            *Component `json:"vae,omitempty"`
}

// Seedvr2VideoUpscaleResult is the result of "seedvr2/video.upscale". With Formats.Video "png" it has the frame outputs, else the others.
type Seedvr2VideoUpscaleResult struct {
	Audio  *Audio
	Frames *Images
	Video  *Video
	// Request is the request as run, with defaults and the seed filled in.
	Request Seedvr2VideoUpscale
}

func (Seedvr2VideoUpscale) kind() string { return "seedvr2/video.upscale" }

func (r Seedvr2VideoUpscale) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Seedvr2VideoUpscale) newResult(r *Result) (*Seedvr2VideoUpscaleResult, error) {
	result := &Seedvr2VideoUpscaleResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	result.Frames, _ = r.Outputs["frames"].(*Images)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// StableAudioAudioGenerate is a request of "stable_audio/audio.generate".
type StableAudioAudioGenerate struct {
	Inputs     StableAudioAudioGenerateInputs     `json:"inputs"`
	Params     StableAudioAudioGenerateParams     `json:"params"`
	Formats    AudioFormats                       `json:"formats,omitzero"`
	Components StableAudioAudioGenerateComponents `json:"components,omitzero"`
}

// StableAudioAudioGenerateInputs are the inputs of "stable_audio/audio.generate".
type StableAudioAudioGenerateInputs struct {
	NegativePrompt *string `json:"negativePrompt,omitempty"`
	Prompt         string  `json:"prompt"`
}

// StableAudioAudioGenerateParams are the params of "stable_audio/audio.generate"; nil takes the default.
type StableAudioAudioGenerateParams struct {
	CFGScale *float64 `json:"cfgScale,omitempty"`
	Duration *float64 `json:"duration,omitempty"`
	Seed     *int64   `json:"seed,omitempty"`
	Steps    *int     `json:"steps,omitempty"`
}

// StableAudioAudioGenerateComponents are the components of "stable_audio/audio.generate"; nil takes the default.
type StableAudioAudioGenerateComponents struct {
	Model *Component `json:"model,omitempty"`
}

// StableAudioAudioGenerateResult is the result of "stable_audio/audio.generate".
type StableAudioAudioGenerateResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request StableAudioAudioGenerate
}

func (StableAudioAudioGenerate) kind() string { return "stable_audio/audio.generate" }

func (r StableAudioAudioGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (StableAudioAudioGenerate) newResult(r *Result) (*StableAudioAudioGenerateResult, error) {
	result := &StableAudioAudioGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// Voxcpm2AudioSpeech is a request of "voxcpm2/audio.speech".
type Voxcpm2AudioSpeech struct {
	Inputs     Voxcpm2AudioSpeechInputs     `json:"inputs"`
	Params     Voxcpm2AudioSpeechParams     `json:"params"`
	Formats    AudioFormats                 `json:"formats,omitzero"`
	Components Voxcpm2AudioSpeechComponents `json:"components,omitzero"`
}

// Voxcpm2AudioSpeechInputs are the inputs of "voxcpm2/audio.speech".
type Voxcpm2AudioSpeechInputs struct {
	Audios        []Media `json:"audios,omitempty"`
	Instruct      *string `json:"instruct,omitempty"`
	Prompt        string  `json:"prompt"`
	ReferenceText *string `json:"referenceText,omitempty"`
}

// Voxcpm2AudioSpeechParams are the params of "voxcpm2/audio.speech"; nil takes the default.
type Voxcpm2AudioSpeechParams struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	MaxTokens *int     `json:"maxTokens,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
}

// Voxcpm2AudioSpeechComponents are the components of "voxcpm2/audio.speech"; nil takes the default.
type Voxcpm2AudioSpeechComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Voxcpm2AudioSpeechResult is the result of "voxcpm2/audio.speech".
type Voxcpm2AudioSpeechResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request Voxcpm2AudioSpeech
}

func (Voxcpm2AudioSpeech) kind() string { return "voxcpm2/audio.speech" }

func (r Voxcpm2AudioSpeech) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Voxcpm2AudioSpeech) newResult(r *Result) (*Voxcpm2AudioSpeechResult, error) {
	result := &Voxcpm2AudioSpeechResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// Yue2AudioGenerate is a request of "yue2/audio.generate".
type Yue2AudioGenerate struct {
	Inputs     Yue2AudioGenerateInputs     `json:"inputs"`
	Params     Yue2AudioGenerateParams     `json:"params"`
	Formats    AudioFormats                `json:"formats,omitzero"`
	Components Yue2AudioGenerateComponents `json:"components,omitzero"`
}

// Yue2AudioGenerateInputs are the inputs of "yue2/audio.generate".
type Yue2AudioGenerateInputs struct {
	Lyrics string `json:"lyrics"`
	Prompt string `json:"prompt"`
}

// Yue2AudioGenerateParams are the params of "yue2/audio.generate"; nil takes the default.
type Yue2AudioGenerateParams struct {
	BPM         *int     `json:"bpm,omitempty"`
	MaxDuration *float64 `json:"maxDuration,omitempty"`
	Mode        *string  `json:"mode,omitempty"`
	Seed        *int64   `json:"seed,omitempty"`
}

// Yue2AudioGenerateComponents are the components of "yue2/audio.generate"; nil takes the default.
type Yue2AudioGenerateComponents struct {
	GenerationConfig *Component `json:"generationConfig,omitempty"`
	Model            *Component `json:"model,omitempty"`
	ModelConfig      *Component `json:"modelConfig,omitempty"`
	Tokenizer        *Component `json:"tokenizer,omitempty"`
	VAE              *Component `json:"vae,omitempty"`
	VAEConfig        *Component `json:"vaeConfig,omitempty"`
}

// Yue2AudioGenerateResult is the result of "yue2/audio.generate".
type Yue2AudioGenerateResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request Yue2AudioGenerate
}

func (Yue2AudioGenerate) kind() string { return "yue2/audio.generate" }

func (r Yue2AudioGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Yue2AudioGenerate) newResult(r *Result) (*Yue2AudioGenerateResult, error) {
	result := &Yue2AudioGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// ZImageImageGenerate is a request of "z_image/image.generate".
type ZImageImageGenerate struct {
	Inputs     ZImageImageGenerateInputs     `json:"inputs"`
	Params     ZImageImageGenerateParams     `json:"params"`
	Components ZImageImageGenerateComponents `json:"components,omitzero"`
}

// ZImageImageGenerateInputs are the inputs of "z_image/image.generate".
type ZImageImageGenerateInputs struct {
	Height int    `json:"height"`
	Prompt string `json:"prompt"`
	Width  int    `json:"width"`
}

// ZImageImageGenerateParams are the params of "z_image/image.generate"; nil takes the default.
type ZImageImageGenerateParams struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
}

// ZImageImageGenerateComponents are the components of "z_image/image.generate"; nil takes the default.
type ZImageImageGenerateComponents struct {
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *Component          `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// ZImageImageGenerateResult is the result of "z_image/image.generate".
type ZImageImageGenerateResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request ZImageImageGenerate
}

func (ZImageImageGenerate) kind() string { return "z_image/image.generate" }

func (r ZImageImageGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (ZImageImageGenerate) newResult(r *Result) (*ZImageImageGenerateResult, error) {
	result := &ZImageImageGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// Zonos2AudioSpeech is a request of "zonos2/audio.speech".
type Zonos2AudioSpeech struct {
	Inputs     Zonos2AudioSpeechInputs     `json:"inputs"`
	Params     Zonos2AudioSpeechParams     `json:"params"`
	Formats    AudioFormats                `json:"formats,omitzero"`
	Components Zonos2AudioSpeechComponents `json:"components,omitzero"`
}

// Zonos2AudioSpeechInputs are the inputs of "zonos2/audio.speech".
type Zonos2AudioSpeechInputs struct {
	Audios []Media `json:"audios"`
	Prompt string  `json:"prompt"`
}

// Zonos2AudioSpeechParams are the params of "zonos2/audio.speech"; nil takes the default.
type Zonos2AudioSpeechParams struct {
	AccurateMode           *bool    `json:"accurateMode,omitempty"`
	CleanSpeakerBackground *bool    `json:"cleanSpeakerBackground,omitempty"`
	MaxTokens              *int     `json:"maxTokens,omitempty"`
	RepetitionPenalty      *float64 `json:"repetitionPenalty,omitempty"`
	Seed                   *int64   `json:"seed,omitempty"`
}

// Zonos2AudioSpeechComponents are the components of "zonos2/audio.speech"; nil takes the default.
type Zonos2AudioSpeechComponents struct {
	DAC            *Component `json:"dac,omitempty"`
	Model          *Component `json:"model,omitempty"`
	SpeakerEncoder *Component `json:"speakerEncoder,omitempty"`
}

// Zonos2AudioSpeechResult is the result of "zonos2/audio.speech".
type Zonos2AudioSpeechResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request Zonos2AudioSpeech
}

func (Zonos2AudioSpeech) kind() string { return "zonos2/audio.speech" }

func (r Zonos2AudioSpeech) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Zonos2AudioSpeech) newResult(r *Result) (*Zonos2AudioSpeechResult, error) {
	result := &Zonos2AudioSpeechResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// Zonos3AudioSpeech is a request of "zonos3/audio.speech".
type Zonos3AudioSpeech struct {
	Inputs     Zonos3AudioSpeechInputs     `json:"inputs"`
	Params     Zonos3AudioSpeechParams     `json:"params"`
	Formats    AudioFormats                `json:"formats,omitzero"`
	Components Zonos3AudioSpeechComponents `json:"components,omitzero"`
}

// Zonos3AudioSpeechInputs are the inputs of "zonos3/audio.speech".
type Zonos3AudioSpeechInputs struct {
	Audios []Media `json:"audios,omitempty"`
	Prompt string  `json:"prompt"`
}

// Zonos3AudioSpeechParams are the params of "zonos3/audio.speech"; nil takes the default.
type Zonos3AudioSpeechParams struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Language  *string  `json:"language,omitempty"`
	MaxTokens *int     `json:"maxTokens,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
}

// Zonos3AudioSpeechComponents are the components of "zonos3/audio.speech"; nil takes the default.
type Zonos3AudioSpeechComponents struct {
	Decoder        *Component `json:"decoder,omitempty"`
	Model          *Component `json:"model,omitempty"`
	SpeakerEncoder *Component `json:"speakerEncoder,omitempty"`
}

// Zonos3AudioSpeechResult is the result of "zonos3/audio.speech".
type Zonos3AudioSpeechResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request Zonos3AudioSpeech
}

func (Zonos3AudioSpeech) kind() string { return "zonos3/audio.speech" }

func (r Zonos3AudioSpeech) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Zonos3AudioSpeech) newResult(r *Result) (*Zonos3AudioSpeechResult, error) {
	result := &Zonos3AudioSpeechResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}
