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
	CodeProviderFailed   Code = "PROVIDER_FAILED"
	CodeServerStopping   Code = "SERVER_STOPPING"
	CodeInternal         Code = "INTERNAL"
)

// BeatsContent is the contents of a Beats.
type BeatsContent struct {
	// Each beat's time in seconds from the start of the audio, in order.
	Beats []float64 `json:"beats"`
	// The beats that start a bar, in order.
	Downbeats []float64 `json:"downbeats"`
}

// Box is the region [X0, X1) × [Y0, Y1) in an image.
type Box struct {
	X0 int `json:"x0"`
	X1 int `json:"x1"`
	Y0 int `json:"y0"`
	Y1 int `json:"y1"`
}

// Camera is the camera that a frame of a video was taken with.
type Camera struct {
	// The 3×4 matrix [R | t], row by row: the point p of the world is at R p + t from the camera, X to the right, Y down and Z forward.
	Extrinsics [][]float64 `json:"extrinsics"`
	// The 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5).
	Intrinsics [][]float64 `json:"intrinsics"`
}

// CamerasContent is the contents of a Cameras.
type CamerasContent struct {
	// One for each frame.
	Cameras []Camera `json:"cameras"`
	// The frame rate of the video.
	FPS float64 `json:"fps"`
}

// CaptionContent is the contents of a Caption.
type CaptionContent struct {
	// What the image or video shows, in English.
	Text string `json:"text"`
}

// ClassScore is how likely a class is.
type ClassScore struct {
	// The name of the class.
	Label string `json:"label"`
	// From 0 to 1. Those of all classes add up to 1.
	Score float64 `json:"score"`
}

// ClassesContent is the contents of a Classes.
type ClassesContent struct {
	// Every class of the model, by descending score.
	Classes []ClassScore `json:"classes"`
}

// Detection is an object found in an image: its region, the name of its class and a score from 0 to 1.
type Detection struct {
	Box Box `json:"box"`
	// The name of the object's class, or the prompt that names it.
	Label string `json:"label"`
	// From 0 to 1.
	Score float64 `json:"score"`
}

// DetectionsContent is the contents of a Detections.
type DetectionsContent struct {
	// The objects found, by descending score.
	Detections []Detection `json:"detections"`
}

// EmbeddingContent is the contents of an Embedding.
type EmbeddingContent struct {
	// Unit length: the dot product of two vectors is their cosine similarity.
	Vector []float64 `json:"vector"`
}

// Face is a face found in an image.
type Face struct {
	Box Box `json:"box"`
	// The five of the face, in order: the subject's right eye, left eye, nose tip, right mouth corner and left mouth corner.
	Landmarks []Landmark `json:"landmarks"`
	// From 0 to 1.
	Score float64 `json:"score"`
}

// FacesContent is the contents of a Faces.
type FacesContent struct {
	// The faces found, by descending score.
	Faces []Face `json:"faces"`
}

// GuideMedia is an input file placed at a frame.
type GuideMedia struct {
	// Must be less than the frame count: `inputs.length` rounded up to 5 + 17n.
	Frame  int    `json:"frame"`
	Path   string `json:"path,omitempty"`
	Upload string `json:"upload,omitempty"`
}

// Health is the state of the server.
type Health struct {
	Backend string `json:"backend"`
	// Device is the Index of the device in Devices that runs jobs.
	Device  int            `json:"device"`
	Devices []HealthDevice `json:"devices"`
	// Loaded is the loaded model, or nil.
	Loaded  *LoadedSession `json:"loaded"`
	Status  string         `json:"status"`
	Version string         `json:"version"`
}

// HealthDevice is a device of the session's backend. Memory is in bytes.
type HealthDevice struct {
	Index int `json:"index"`
	// Bytes.
	MemoryFree int64 `json:"memoryFree"`
	// Bytes.
	MemoryTotal int64  `json:"memoryTotal"`
	Name        string `json:"name"`
}

// IntrinsicsContent is the contents of an Intrinsics.
type IntrinsicsContent struct {
	// The 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5).
	Matrix [][]float64 `json:"matrix"`
}

// Keypoint is a point of a body.
type Keypoint struct {
	// How sure the model is of the point. At 0 or below, `x` and `y` have no meaning.
	Score float64 `json:"score"`
	// In pixels from the left edge of the image, which it can lie outside of.
	X float64 `json:"x"`
	// In pixels from the top edge of the image, which it can lie outside of.
	Y float64 `json:"y"`
}

// Landmark is a point of a face.
type Landmark struct {
	// In pixels from the left edge of the image, which it can lie outside of.
	X float64 `json:"x"`
	// In pixels from the top edge of the image, which it can lie outside of.
	Y float64 `json:"y"`
}

// LoadedSession is the model configuration a session holds.
type LoadedSession struct {
	ConfigID string `json:"configId"`
	Family   string `json:"family"`
	// Variant is empty for the family's default variant.
	Variant string `json:"variant,omitempty"`
}

// LogRecord is one line of a job log.
type LogRecord struct {
	Level   string `json:"level"`
	Message string `json:"message"`
}

// Media is an input file: Path in a request. The request of a result has Upload, the uploaded
// content the session ran with, in its place.
type Media struct {
	Path   string `json:"path,omitempty"`
	Upload string `json:"upload,omitempty"`
}

// ObjectTrack is an object followed through a video.
type ObjectTrack struct {
	// Where the object is, by frame.
	Boxes []TrackedBox `json:"boxes"`
	ID    int          `json:"id"`
	// The name of the object's class, or the prompt that names it.
	Label string `json:"label"`
}

// Point is a pixel in an image.
type Point struct {
	// Foreground is whether the pixel belongs to the subject; nil is true.
	Foreground *bool `json:"foreground,omitempty"`
	X          int   `json:"x"`
	Y          int   `json:"y"`
}

// Pose is a person in an image.
type Pose struct {
	// The 133 keypoints of COCO-WholeBody in its order: 17 of the body from the nose down, 6 of the feet, 68 of the face, 21 of the left hand and 21 of the right.
	Keypoints []Keypoint `json:"keypoints"`
}

// PosesContent is the contents of a Poses.
type PosesContent struct {
	// The people, in the order of `boxes`.
	Poses []Pose `json:"poses"`
}

// Shot is the frames [start, end) of a video.
type Shot struct {
	End   int `json:"end"`
	Start int `json:"start"`
}

// ShotsContent is the contents of a Shots.
type ShotsContent struct {
	// The frame rate of the video.
	FPS float64 `json:"fps"`
	// The shots, in order.
	Shots []Shot `json:"shots"`
}

// Take is an earlier take: its Text and its Audio.
type Take struct {
	Audio Media  `json:"audio"`
	Text  string `json:"text"`
}

// TrackedBox is where an object is in a frame of a video.
type TrackedBox struct {
	Box Box `json:"box"`
	// 0-based.
	Frame int `json:"frame"`
	// From 0 to 1.
	Score float64 `json:"score"`
}

// TrackedPoint is where a point is in a frame of a video.
type TrackedPoint struct {
	// Whether the point is in sight. Where it is not, its place is a guess.
	Visible bool `json:"visible"`
	// In pixels from the left edge of the frame, which it can lie outside of.
	X float64 `json:"x"`
	// In pixels from the top edge of the frame, which it can lie outside of.
	Y float64 `json:"y"`
}

// TracksContent is the contents of a Tracks.
type TracksContent struct {
	// The frame rate of the video.
	FPS float64 `json:"fps"`
	// The objects, by `id`.
	Tracks []ObjectTrack `json:"tracks"`
}

// TrajectoriesContent is the contents of a Trajectories.
type TrajectoriesContent struct {
	// The frame rate of the video.
	FPS float64 `json:"fps"`
	// One for each of `points`, in its order.
	Trajectories []Trajectory `json:"trajectories"`
}

// Trajectory is where a point goes through a video.
type Trajectory struct {
	// One for each frame.
	Positions []TrackedPoint `json:"positions"`
}

// TranscriptContent is the contents of a Transcript.
type TranscriptContent struct {
	// The language's code, null when no speech was heard or the family did not identify it.
	Language *string `json:"language"`
	// The transcript's parts in order, each a word, a character, a tokenizer piece or a speaker's turn by the family and the language.
	Spans []TranscriptSpan `json:"spans"`
	Text  string           `json:"text"`
}

// TranscriptSpan is a part of a transcript. Start and End are seconds from the start of the audio.
type TranscriptSpan struct {
	// Seconds from the start of the audio.
	End float64 `json:"end"`
	// The speaker's label, null when the family does not tell speakers apart.
	Speaker *string `json:"speaker"`
	// Seconds from the start of the audio.
	Start float64 `json:"start"`
	Text  string  `json:"text"`
}

// VideoInput is a WebM file at Path, or Frames with FPS and an optional Audio. Path becomes Upload
// like a Media's.
type VideoInput struct {
	Audio  *Media  `json:"audio,omitempty"`
	FPS    float64 `json:"fps,omitempty"`
	Frames []Media `json:"frames,omitempty"`
	Path   string  `json:"path,omitempty"`
	Upload string  `json:"upload,omitempty"`
}

// VoiceReference is a voice sample: its Audio and what it says, Text.
type VoiceReference struct {
	Audio Media `json:"audio"`
	// What `audio` says, without speaker tags.
	Text string `json:"text,omitempty"`
}

// Audio is a WAV or Ogg Vorbis file.
type Audio struct {
	File
	SampleRate int
	Channels   int
}

func (*Audio) output() {}

// Beats is a JSON file of a BeatsContent.
type Beats struct{ JSONFile[BeatsContent] }

func (*Beats) output() {}

// Cameras is a JSON file of a CamerasContent.
type Cameras struct{ JSONFile[CamerasContent] }

func (*Cameras) output() {}

// Caption is a JSON file of a CaptionContent.
type Caption struct{ JSONFile[CaptionContent] }

func (*Caption) output() {}

// Classes is a JSON file of a ClassesContent.
type Classes struct{ JSONFile[ClassesContent] }

func (*Classes) output() {}

// Detections is a JSON file of a DetectionsContent.
type Detections struct{ JSONFile[DetectionsContent] }

func (*Detections) output() {}

// Embedding is a JSON file of an EmbeddingContent.
type Embedding struct{ JSONFile[EmbeddingContent] }

func (*Embedding) output() {}

// Faces is a JSON file of a FacesContent.
type Faces struct{ JSONFile[FacesContent] }

func (*Faces) output() {}

// Image is a PNG image.
type Image struct {
	File
	Width  int
	Height int
}

func (*Image) output() {}

func (*Images) output() {}

// Intrinsics is a JSON file of an IntrinsicsContent.
type Intrinsics struct{ JSONFile[IntrinsicsContent] }

func (*Intrinsics) output() {}

// Poses is a JSON file of a PosesContent.
type Poses struct{ JSONFile[PosesContent] }

func (*Poses) output() {}

// Raster is float32 values without a header, `channels` per pixel, row by row from the top left; for video, frame after frame.
type Raster struct {
	File
	Width     int
	Height    int
	Channels  int
	DType     string
	ByteOrder string
	Layout    string
	// The number of frames. Present for video.
	Count int
	// Present for video.
	FPS float64
}

func (*Raster) output() {}

// Shots is a JSON file of a ShotsContent.
type Shots struct{ JSONFile[ShotsContent] }

func (*Shots) output() {}

// Tracks is a JSON file of a TracksContent.
type Tracks struct{ JSONFile[TracksContent] }

func (*Tracks) output() {}

// Trajectories is a JSON file of a TrajectoriesContent.
type Trajectories struct{ JSONFile[TrajectoriesContent] }

func (*Trajectories) output() {}

// Transcript is a JSON file of a TranscriptContent.
type Transcript struct{ JSONFile[TranscriptContent] }

func (*Transcript) output() {}

// Video is a WebM file of Count frames.
type Video struct {
	File
	// Number of frames.
	Count  int
	Width  int
	Height int
	FPS    float64
	// Audio is the audio track, or nil.
	Audio *AudioTrack
}

// AudioTrack is the audio track of a Video.
type AudioTrack struct {
	SampleRate int `json:"sampleRate"`
	Channels   int `json:"channels"`
}

func (*Video) output() {}

// newOutput returns an empty output of a type, or nil for an unknown one.
func newOutput(typ string) Output {
	switch typ {
	case "audio":
		return &Audio{}
	case "beats":
		return &Beats{}
	case "cameras":
		return &Cameras{}
	case "caption":
		return &Caption{}
	case "classes":
		return &Classes{}
	case "detections":
		return &Detections{}
	case "embedding":
		return &Embedding{}
	case "faces":
		return &Faces{}
	case "image":
		return &Image{}
	case "images":
		return &Images{}
	case "intrinsics":
		return &Intrinsics{}
	case "poses":
		return &Poses{}
	case "raster":
		return &Raster{}
	case "shots":
		return &Shots{}
	case "tracks":
		return &Tracks{}
	case "trajectories":
		return &Trajectories{}
	case "transcript":
		return &Transcript{}
	case "video":
		return &Video{}
	}
	return nil
}

// AudioFormats are the formats of an audio output. Audio is "wav", the default, or "ogg".
type AudioFormats struct {
	Audio string `json:"audio,omitempty"`
}

// BeatsFormats are the formats of a beats output. Beats is "json", the default.
type BeatsFormats struct {
	Beats string `json:"beats,omitempty"`
}

// CaptionFormats are the formats of a caption output. Caption is "json", the default.
type CaptionFormats struct {
	Caption string `json:"caption,omitempty"`
}

// ClassesFormats are the formats of a classes output. Classes is "json", the default.
type ClassesFormats struct {
	Classes string `json:"classes,omitempty"`
}

// DetectionsFormats are the formats of a detections output. Detections is "json", the default.
type DetectionsFormats struct {
	Detections string `json:"detections,omitempty"`
}

// EmbeddingFormats are the formats of an embedding output. Embedding is "json", the default.
type EmbeddingFormats struct {
	Embedding string `json:"embedding,omitempty"`
}

// FacesFormats are the formats of a faces output. Faces is "json", the default.
type FacesFormats struct {
	Faces string `json:"faces,omitempty"`
}

// ImageFormats are the formats of an image output. Image is "png", the default.
type ImageFormats struct {
	Image string `json:"image,omitempty"`
}

// PosesFormats are the formats of a poses output. Poses is "json", the default.
type PosesFormats struct {
	Poses string `json:"poses,omitempty"`
}

// RasterFormats are the formats of a raster output. Raster is "f32", the default.
type RasterFormats struct {
	Raster string `json:"raster,omitempty"`
}

// ShotsFormats are the formats of a shots output. Shots is "json", the default.
type ShotsFormats struct {
	Shots string `json:"shots,omitempty"`
}

// TracksFormats are the formats of a tracks output. Tracks is "json", the default.
type TracksFormats struct {
	Tracks string `json:"tracks,omitempty"`
}

// TrajectoriesFormats are the formats of a trajectories output. Trajectories is "json", the default.
type TrajectoriesFormats struct {
	Trajectories string `json:"trajectories,omitempty"`
}

// TranscriptFormats are the formats of a transcript output. Transcript is "json", the default.
type TranscriptFormats struct {
	Transcript string `json:"transcript,omitempty"`
}

// VideoFormats are the output formats of a video operation; set at most one of Video, Images,
// Image, Audio and Raster. Video "webm", the default, gives the video with its audio inside, and
// Frames gives those 0-based frames beside it, as PNG. Images "png" gives every frame. Image "png"
// with Frame gives only that 0-based frame. A negative frame counts from the end: -1 is the last. Audio, "wav" or
// "ogg", gives the audio alone, of an operation with audio. Raster "f32" gives the float32 values of
// every frame, of an operation with a raster.
type VideoFormats struct {
	Audio  string `json:"audio,omitempty"`
	Frame  *int   `json:"frame,omitempty"`
	Frames []int  `json:"frames,omitzero"`
	Image  string `json:"image,omitempty"`
	Images string `json:"images,omitempty"`
	Raster string `json:"raster,omitempty"`
	Video  string `json:"video,omitempty"`
}

// The input keys of each kind that hold files.
var mediaInputs = map[string][]string{
	"ace_step/audio.generate":                    {},
	"anima/image.generate":                       {},
	"anyline/image.lineart":                      {"images"},
	"beat_this/audio.beats":                      {"audios"},
	"ben2/image.matte":                           {"images"},
	"birefnet/image.matte":                       {"images"},
	"birefnet:matting/image.matte":               {"images"},
	"bs_roformer/audio.separate":                 {"audios"},
	"chatterbox/audio.revoice":                   {"audios", "references"},
	"chatterbox/audio.speech":                    {"references"},
	"cohere_asr2/audio.transcribe":               {"audios"},
	"cosyvoice3/audio.revoice":                   {"audios", "references"},
	"cosyvoice3/audio.speech":                    {"references"},
	"cotracker3/video.track":                     {"videos"},
	"ddcolor/image.colorize":                     {"images"},
	"depth_anything3/image.geometry":             {"images"},
	"depth_anything3:video/video.geometry":       {"videos"},
	"dinov2/image.embed":                         {"images"},
	"dwpose/image.pose":                          {"images"},
	"fgt/video.inpaint":                          {"masks", "videos"},
	"fibo2/image.edit":                           {"images"},
	"fibo2/image.generate":                       {},
	"fish_drama3/audio.speech":                   {"previousTakes", "references"},
	"flux3/image.edit":                           {"images"},
	"flux3/image.generate":                       {},
	"git/image.caption":                          {"images"},
	"git:vatex/video.caption":                    {"videos"},
	"htdemucs/audio.separate":                    {"audios"},
	"ideogram4/image.generate":                   {},
	"irodori_tts/audio.speech":                   {"references"},
	"kandinsky_imagesr/image.upscale":            {"images"},
	"krea2/image.generate":                       {},
	"lama/image.inpaint":                         {"images", "masks"},
	"ltx2/video.generate":                        {"images"},
	"ltx2:base/video.generate":                   {"images"},
	"meanvc2/audio.revoice":                      {"audios", "references"},
	"minimax_h3/video.generate":                  {"images"},
	"minimax_h3:base/video.generate":             {"images"},
	"minimax_h3:ref2va/video.generate":           {"audios", "guideAudios", "guideImages", "images", "videos"},
	"minimax_h3:ref2va_base/video.generate":      {"audios", "guideAudios", "guideImages", "images", "videos"},
	"minimax_h3_image/image.edit":                {"images"},
	"minimax_music3/audio.generate":              {},
	"moge2/image.geometry":                       {"images"},
	"moge3/image.geometry":                       {"images"},
	"moss_image/image.generate":                  {},
	"moss_soundeffect/audio.generate":            {},
	"moss_transcribe_diarize/audio.transcribe":   {"audios"},
	"nafnet/image.enhance":                       {"images"},
	"nafnet:deblur/image.enhance":                {"images"},
	"qwen3_asr/audio.transcribe":                 {"audios"},
	"qwen3_tts/audio.speech":                     {"references"},
	"qwen3_tts:voicedesign/audio.speech":         {},
	"qwen_image2_1/image.edit":                   {"images"},
	"qwen_image2_1/image.generate":               {},
	"real_cugan/image.upscale":                   {"images"},
	"realesrgan/image.upscale":                   {"images"},
	"realesrgan:animevideov3/image.upscale":      {"images"},
	"relay_vsr/video.upscale":                    {"videos"},
	"rf_detr/image.detect":                       {"images"},
	"rf_detr/video.track":                        {"videos"},
	"rife/video.interpolate":                     {"videos"},
	"rtmw/image.pose":                            {"images"},
	"sam/image.segment":                          {"images"},
	"sam2_1/image.segment":                       {"images"},
	"sam2_1/video.segment":                       {"videos"},
	"sam3/image.segment":                         {"images"},
	"sam3_1/image.segment":                       {"images"},
	"sam3_1/video.segment":                       {"videos"},
	"seedvr2/video.upscale":                      {"videos"},
	"sidon/audio.enhance":                        {"audios"},
	"siglip2/image.embed":                        {"images"},
	"siglip2/text.embed":                         {},
	"stable_audio/audio.generate":                {},
	"transnet2/video.shots":                      {"videos"},
	"video_depth_anything/video.geometry":        {"videos"},
	"video_depth_anything:metric/video.geometry": {"videos"},
	"videomae/video.classify":                    {"videos"},
	"videoprism/text.embed":                      {},
	"videoprism/video.embed":                     {"videos"},
	"vitmatte/image.matte":                       {"images", "masks"},
	"voice_isolator/audio.enhance":               {"audios"},
	"voxcpm2/audio.speech":                       {"references"},
	"yue2/audio.generate":                        {},
	"yunet/image.detect":                         {"images"},
	"z_image/image.generate":                     {},
	"zonos2/audio.speech":                        {"references"},
	"zonos3/audio.speech":                        {"references"},
}

// AceStepAudioGenerate is a request of "ace_step/audio.generate".
type AceStepAudioGenerate struct {
	Inputs     AceStepAudioGenerateInputs     `json:"inputs"`
	Formats    AudioFormats                   `json:"formats,omitzero"`
	Components AceStepAudioGenerateComponents `json:"components,omitzero"`
}

// AceStepAudioGenerateInputs are the inputs of "ace_step/audio.generate"; nil takes the default.
type AceStepAudioGenerateInputs struct {
	BPM                 *int     `json:"bpm,omitempty"`
	CFGScale            *float64 `json:"cfgScale,omitempty"`
	Duration            *int     `json:"duration,omitempty"`
	Keyscale            *string  `json:"keyscale,omitempty"`
	Language            *string  `json:"language,omitempty"`
	LmCFGScale          *float64 `json:"lmCfgScale,omitempty"`
	LmRepetitionPenalty *float64 `json:"lmRepetitionPenalty,omitempty"`
	LmTemperature       *float64 `json:"lmTemperature,omitempty"`
	LmTopK              *int     `json:"lmTopK,omitempty"`
	LmTopP              *float64 `json:"lmTopP,omitempty"`
	Lyrics              *string  `json:"lyrics,omitempty"`
	NegativePrompt      *string  `json:"negativePrompt,omitempty"`
	Prompt              string   `json:"prompt"`
	Sampler             *string  `json:"sampler,omitempty"`
	Seed                *int64   `json:"seed,omitempty"`
	Shift               *float64 `json:"shift,omitempty"`
	Steps               *int     `json:"steps,omitempty"`
	Thinking            *bool    `json:"thinking,omitempty"`
	Timesignature       *string  `json:"timesignature,omitempty"`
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
	Formats    ImageFormats                 `json:"formats,omitzero"`
	Components AnimaImageGenerateComponents `json:"components,omitzero"`
}

// AnimaImageGenerateInputs are the inputs of "anima/image.generate"; nil takes the default.
type AnimaImageGenerateInputs struct {
	CFGScale       *float64 `json:"cfgScale,omitempty"`
	Eta            *float64 `json:"eta,omitempty"`
	Height         int      `json:"height"`
	NegativePrompt *string  `json:"negativePrompt,omitempty"`
	Prompt         string   `json:"prompt"`
	Sampler        *string  `json:"sampler,omitempty"`
	Scheduler      *string  `json:"scheduler,omitempty"`
	Seed           *int64   `json:"seed,omitempty"`
	Shift          *float64 `json:"shift,omitempty"`
	Steps          *int     `json:"steps,omitempty"`
	Width          int      `json:"width"`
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

// AnylineImageLineart is a request of "anyline/image.lineart".
type AnylineImageLineart struct {
	Inputs     AnylineImageLineartInputs     `json:"inputs"`
	Formats    ImageFormats                  `json:"formats,omitzero"`
	Components AnylineImageLineartComponents `json:"components,omitzero"`
}

// AnylineImageLineartInputs are the inputs of "anyline/image.lineart"; nil takes the default.
type AnylineImageLineartInputs struct {
	Images     []Media `json:"images"`
	InputSize  *int    `json:"inputSize,omitempty"`
	LowerBound *int    `json:"lowerBound,omitempty"`
	MinSize    *int    `json:"minSize,omitempty"`
	UpperBound *int    `json:"upperBound,omitempty"`
}

// AnylineImageLineartComponents are the components of "anyline/image.lineart"; nil takes the default.
type AnylineImageLineartComponents struct {
	Model *Component `json:"model,omitempty"`
}

// AnylineImageLineartResult is the result of "anyline/image.lineart".
type AnylineImageLineartResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request AnylineImageLineart
}

func (AnylineImageLineart) kind() string { return "anyline/image.lineart" }

func (r AnylineImageLineart) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (AnylineImageLineart) newResult(r *Result) (*AnylineImageLineartResult, error) {
	result := &AnylineImageLineartResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// BeatThisAudioBeats is a request of "beat_this/audio.beats".
type BeatThisAudioBeats struct {
	Inputs     BeatThisAudioBeatsInputs     `json:"inputs"`
	Formats    BeatsFormats                 `json:"formats,omitzero"`
	Components BeatThisAudioBeatsComponents `json:"components,omitzero"`
}

// BeatThisAudioBeatsInputs are the inputs of "beat_this/audio.beats"; nil takes the default.
type BeatThisAudioBeatsInputs struct {
	Audios []Media `json:"audios"`
}

// BeatThisAudioBeatsComponents are the components of "beat_this/audio.beats"; nil takes the default.
type BeatThisAudioBeatsComponents struct {
	Model *Component `json:"model,omitempty"`
}

// BeatThisAudioBeatsResult is the result of "beat_this/audio.beats".
type BeatThisAudioBeatsResult struct {
	Beats *Beats
	// Request is the request as run, with defaults and the seed filled in.
	Request BeatThisAudioBeats
}

func (BeatThisAudioBeats) kind() string { return "beat_this/audio.beats" }

func (r BeatThisAudioBeats) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (BeatThisAudioBeats) newResult(r *Result) (*BeatThisAudioBeatsResult, error) {
	result := &BeatThisAudioBeatsResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Beats, _ = r.Outputs["beats"].(*Beats)
	return result, nil
}

// Ben2ImageMatte is a request of "ben2/image.matte".
type Ben2ImageMatte struct {
	Inputs     Ben2ImageMatteInputs     `json:"inputs"`
	Formats    ImageFormats             `json:"formats,omitzero"`
	Components Ben2ImageMatteComponents `json:"components,omitzero"`
}

// Ben2ImageMatteInputs are the inputs of "ben2/image.matte"; nil takes the default.
type Ben2ImageMatteInputs struct {
	Images           []Media `json:"images"`
	InputSize        *int    `json:"inputSize,omitempty"`
	RefineForeground *bool   `json:"refineForeground,omitempty"`
}

// Ben2ImageMatteComponents are the components of "ben2/image.matte"; nil takes the default.
type Ben2ImageMatteComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Ben2ImageMatteResult is the result of "ben2/image.matte".
type Ben2ImageMatteResult struct {
	Image *Image
	Mask  *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request Ben2ImageMatte
}

func (Ben2ImageMatte) kind() string { return "ben2/image.matte" }

func (r Ben2ImageMatte) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Ben2ImageMatte) newResult(r *Result) (*Ben2ImageMatteResult, error) {
	result := &Ben2ImageMatteResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Mask, _ = r.Outputs["mask"].(*Image)
	return result, nil
}

// BirefnetImageMatte is a request of "birefnet/image.matte".
type BirefnetImageMatte struct {
	Inputs     BirefnetImageMatteInputs     `json:"inputs"`
	Formats    ImageFormats                 `json:"formats,omitzero"`
	Components BirefnetImageMatteComponents `json:"components,omitzero"`
}

// BirefnetImageMatteInputs are the inputs of "birefnet/image.matte"; nil takes the default.
type BirefnetImageMatteInputs struct {
	Images    []Media `json:"images"`
	InputSize *int    `json:"inputSize,omitempty"`
}

// BirefnetImageMatteComponents are the components of "birefnet/image.matte"; nil takes the default.
type BirefnetImageMatteComponents struct {
	Model *Component `json:"model,omitempty"`
}

// BirefnetImageMatteResult is the result of "birefnet/image.matte".
type BirefnetImageMatteResult struct {
	Image *Image
	Mask  *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request BirefnetImageMatte
}

func (BirefnetImageMatte) kind() string { return "birefnet/image.matte" }

func (r BirefnetImageMatte) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (BirefnetImageMatte) newResult(r *Result) (*BirefnetImageMatteResult, error) {
	result := &BirefnetImageMatteResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Mask, _ = r.Outputs["mask"].(*Image)
	return result, nil
}

// BirefnetMattingImageMatte is a request of "birefnet:matting/image.matte".
type BirefnetMattingImageMatte struct {
	Inputs     BirefnetMattingImageMatteInputs     `json:"inputs"`
	Formats    ImageFormats                        `json:"formats,omitzero"`
	Components BirefnetMattingImageMatteComponents `json:"components,omitzero"`
}

// BirefnetMattingImageMatteInputs are the inputs of "birefnet:matting/image.matte"; nil takes the default.
type BirefnetMattingImageMatteInputs struct {
	Images    []Media `json:"images"`
	InputSize *int    `json:"inputSize,omitempty"`
}

// BirefnetMattingImageMatteComponents are the components of "birefnet:matting/image.matte"; nil takes the default.
type BirefnetMattingImageMatteComponents struct {
	Model *Component `json:"model,omitempty"`
}

// BirefnetMattingImageMatteResult is the result of "birefnet:matting/image.matte".
type BirefnetMattingImageMatteResult struct {
	Image *Image
	Mask  *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request BirefnetMattingImageMatte
}

func (BirefnetMattingImageMatte) kind() string { return "birefnet:matting/image.matte" }

func (r BirefnetMattingImageMatte) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (BirefnetMattingImageMatte) newResult(r *Result) (*BirefnetMattingImageMatteResult, error) {
	result := &BirefnetMattingImageMatteResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Mask, _ = r.Outputs["mask"].(*Image)
	return result, nil
}

// BsRoformerAudioSeparate is a request of "bs_roformer/audio.separate".
type BsRoformerAudioSeparate struct {
	Inputs     BsRoformerAudioSeparateInputs     `json:"inputs"`
	Formats    AudioFormats                      `json:"formats,omitzero"`
	Components BsRoformerAudioSeparateComponents `json:"components,omitzero"`
}

// BsRoformerAudioSeparateInputs are the inputs of "bs_roformer/audio.separate"; nil takes the default.
type BsRoformerAudioSeparateInputs struct {
	Audios []Media `json:"audios"`
}

// BsRoformerAudioSeparateComponents are the components of "bs_roformer/audio.separate"; nil takes the default.
type BsRoformerAudioSeparateComponents struct {
	Model *Component `json:"model,omitempty"`
}

// BsRoformerAudioSeparateResult is the result of "bs_roformer/audio.separate".
type BsRoformerAudioSeparateResult struct {
	Instrumental *Audio
	Vocals       *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request BsRoformerAudioSeparate
}

func (BsRoformerAudioSeparate) kind() string { return "bs_roformer/audio.separate" }

func (r BsRoformerAudioSeparate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (BsRoformerAudioSeparate) newResult(r *Result) (*BsRoformerAudioSeparateResult, error) {
	result := &BsRoformerAudioSeparateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Instrumental, _ = r.Outputs["instrumental"].(*Audio)
	result.Vocals, _ = r.Outputs["vocals"].(*Audio)
	return result, nil
}

// ChatterboxAudioRevoice is a request of "chatterbox/audio.revoice".
type ChatterboxAudioRevoice struct {
	Inputs     ChatterboxAudioRevoiceInputs     `json:"inputs"`
	Formats    AudioFormats                     `json:"formats,omitzero"`
	Components ChatterboxAudioRevoiceComponents `json:"components,omitzero"`
}

// ChatterboxAudioRevoiceInputs are the inputs of "chatterbox/audio.revoice"; nil takes the default.
type ChatterboxAudioRevoiceInputs struct {
	Audios       []Media          `json:"audios"`
	FlowCFGScale *float64         `json:"flowCfgScale,omitempty"`
	References   []VoiceReference `json:"references"`
	Seed         *int64           `json:"seed,omitempty"`
	Steps        *int             `json:"steps,omitempty"`
}

// ChatterboxAudioRevoiceComponents are the components of "chatterbox/audio.revoice"; nil takes the default.
type ChatterboxAudioRevoiceComponents struct {
	Model *Component `json:"model,omitempty"`
}

// ChatterboxAudioRevoiceResult is the result of "chatterbox/audio.revoice".
type ChatterboxAudioRevoiceResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request ChatterboxAudioRevoice
}

func (ChatterboxAudioRevoice) kind() string { return "chatterbox/audio.revoice" }

func (r ChatterboxAudioRevoice) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (ChatterboxAudioRevoice) newResult(r *Result) (*ChatterboxAudioRevoiceResult, error) {
	result := &ChatterboxAudioRevoiceResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// ChatterboxAudioSpeech is a request of "chatterbox/audio.speech".
type ChatterboxAudioSpeech struct {
	Inputs     ChatterboxAudioSpeechInputs     `json:"inputs"`
	Formats    AudioFormats                    `json:"formats,omitzero"`
	Components ChatterboxAudioSpeechComponents `json:"components,omitzero"`
}

// ChatterboxAudioSpeechInputs are the inputs of "chatterbox/audio.speech"; nil takes the default.
type ChatterboxAudioSpeechInputs struct {
	CFGScale          *float64         `json:"cfgScale,omitempty"`
	Exaggeration      *float64         `json:"exaggeration,omitempty"`
	FlowCFGScale      *float64         `json:"flowCfgScale,omitempty"`
	Language          *string          `json:"language,omitempty"`
	MaxTokens         *int             `json:"maxTokens,omitempty"`
	MinP              *float64         `json:"minP,omitempty"`
	Prompt            string           `json:"prompt"`
	References        []VoiceReference `json:"references"`
	RepetitionPenalty *float64         `json:"repetitionPenalty,omitempty"`
	Seed              *int64           `json:"seed,omitempty"`
	Temperature       *float64         `json:"temperature,omitempty"`
	TopP              *float64         `json:"topP,omitempty"`
}

// ChatterboxAudioSpeechComponents are the components of "chatterbox/audio.speech"; nil takes the default.
type ChatterboxAudioSpeechComponents struct {
	Model *Component `json:"model,omitempty"`
}

// ChatterboxAudioSpeechResult is the result of "chatterbox/audio.speech".
type ChatterboxAudioSpeechResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request ChatterboxAudioSpeech
}

func (ChatterboxAudioSpeech) kind() string { return "chatterbox/audio.speech" }

func (r ChatterboxAudioSpeech) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (ChatterboxAudioSpeech) newResult(r *Result) (*ChatterboxAudioSpeechResult, error) {
	result := &ChatterboxAudioSpeechResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// CohereAsr2AudioTranscribe is a request of "cohere_asr2/audio.transcribe".
type CohereAsr2AudioTranscribe struct {
	Inputs     CohereAsr2AudioTranscribeInputs     `json:"inputs"`
	Formats    TranscriptFormats                   `json:"formats,omitzero"`
	Components CohereAsr2AudioTranscribeComponents `json:"components,omitzero"`
}

// CohereAsr2AudioTranscribeInputs are the inputs of "cohere_asr2/audio.transcribe"; nil takes the default.
type CohereAsr2AudioTranscribeInputs struct {
	Audios         []Media `json:"audios"`
	Language       *string `json:"language,omitempty"`
	MaxTokens      *int    `json:"maxTokens,omitempty"`
	NumBeams       *int    `json:"numBeams,omitempty"`
	Timestamps     *bool   `json:"timestamps,omitempty"`
	TranscriptMode *string `json:"transcriptMode,omitempty"`
}

// CohereAsr2AudioTranscribeComponents are the components of "cohere_asr2/audio.transcribe"; nil takes the default.
type CohereAsr2AudioTranscribeComponents struct {
	Model *Component `json:"model,omitempty"`
}

// CohereAsr2AudioTranscribeResult is the result of "cohere_asr2/audio.transcribe".
type CohereAsr2AudioTranscribeResult struct {
	Transcript *Transcript
	// Request is the request as run, with defaults and the seed filled in.
	Request CohereAsr2AudioTranscribe
}

func (CohereAsr2AudioTranscribe) kind() string { return "cohere_asr2/audio.transcribe" }

func (r CohereAsr2AudioTranscribe) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (CohereAsr2AudioTranscribe) newResult(r *Result) (*CohereAsr2AudioTranscribeResult, error) {
	result := &CohereAsr2AudioTranscribeResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Transcript, _ = r.Outputs["transcript"].(*Transcript)
	return result, nil
}

// Cosyvoice3AudioRevoice is a request of "cosyvoice3/audio.revoice".
type Cosyvoice3AudioRevoice struct {
	Inputs     Cosyvoice3AudioRevoiceInputs     `json:"inputs"`
	Formats    AudioFormats                     `json:"formats,omitzero"`
	Components Cosyvoice3AudioRevoiceComponents `json:"components,omitzero"`
}

// Cosyvoice3AudioRevoiceInputs are the inputs of "cosyvoice3/audio.revoice"; nil takes the default.
type Cosyvoice3AudioRevoiceInputs struct {
	Audios     []Media          `json:"audios"`
	References []VoiceReference `json:"references"`
	Seed       *int64           `json:"seed,omitempty"`
	Speed      *float64         `json:"speed,omitempty"`
	Steps      *int             `json:"steps,omitempty"`
}

// Cosyvoice3AudioRevoiceComponents are the components of "cosyvoice3/audio.revoice"; nil takes the default.
type Cosyvoice3AudioRevoiceComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Cosyvoice3AudioRevoiceResult is the result of "cosyvoice3/audio.revoice".
type Cosyvoice3AudioRevoiceResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request Cosyvoice3AudioRevoice
}

func (Cosyvoice3AudioRevoice) kind() string { return "cosyvoice3/audio.revoice" }

func (r Cosyvoice3AudioRevoice) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Cosyvoice3AudioRevoice) newResult(r *Result) (*Cosyvoice3AudioRevoiceResult, error) {
	result := &Cosyvoice3AudioRevoiceResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// Cosyvoice3AudioSpeech is a request of "cosyvoice3/audio.speech".
type Cosyvoice3AudioSpeech struct {
	Inputs     Cosyvoice3AudioSpeechInputs     `json:"inputs"`
	Formats    AudioFormats                    `json:"formats,omitzero"`
	Components Cosyvoice3AudioSpeechComponents `json:"components,omitzero"`
}

// Cosyvoice3AudioSpeechInputs are the inputs of "cosyvoice3/audio.speech"; nil takes the default.
type Cosyvoice3AudioSpeechInputs struct {
	Instruct   *string          `json:"instruct,omitempty"`
	Prompt     string           `json:"prompt"`
	References []VoiceReference `json:"references"`
	Seed       *int64           `json:"seed,omitempty"`
	Speed      *float64         `json:"speed,omitempty"`
	Steps      *int             `json:"steps,omitempty"`
	TopK       *int             `json:"topK,omitempty"`
}

// Cosyvoice3AudioSpeechComponents are the components of "cosyvoice3/audio.speech"; nil takes the default.
type Cosyvoice3AudioSpeechComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Cosyvoice3AudioSpeechResult is the result of "cosyvoice3/audio.speech".
type Cosyvoice3AudioSpeechResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request Cosyvoice3AudioSpeech
}

func (Cosyvoice3AudioSpeech) kind() string { return "cosyvoice3/audio.speech" }

func (r Cosyvoice3AudioSpeech) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Cosyvoice3AudioSpeech) newResult(r *Result) (*Cosyvoice3AudioSpeechResult, error) {
	result := &Cosyvoice3AudioSpeechResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// Cotracker3VideoTrack is a request of "cotracker3/video.track".
type Cotracker3VideoTrack struct {
	Inputs     Cotracker3VideoTrackInputs     `json:"inputs"`
	Formats    TrajectoriesFormats            `json:"formats,omitzero"`
	Components Cotracker3VideoTrackComponents `json:"components,omitzero"`
}

// Cotracker3VideoTrackInputs are the inputs of "cotracker3/video.track"; nil takes the default.
type Cotracker3VideoTrackInputs struct {
	Points []Point      `json:"points"`
	Videos []VideoInput `json:"videos"`
}

// Cotracker3VideoTrackComponents are the components of "cotracker3/video.track"; nil takes the default.
type Cotracker3VideoTrackComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Cotracker3VideoTrackResult is the result of "cotracker3/video.track".
type Cotracker3VideoTrackResult struct {
	Trajectories *Trajectories
	// Request is the request as run, with defaults and the seed filled in.
	Request Cotracker3VideoTrack
}

func (Cotracker3VideoTrack) kind() string { return "cotracker3/video.track" }

func (r Cotracker3VideoTrack) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Cotracker3VideoTrack) newResult(r *Result) (*Cotracker3VideoTrackResult, error) {
	result := &Cotracker3VideoTrackResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Trajectories, _ = r.Outputs["trajectories"].(*Trajectories)
	return result, nil
}

// DdcolorImageColorize is a request of "ddcolor/image.colorize".
type DdcolorImageColorize struct {
	Inputs     DdcolorImageColorizeInputs     `json:"inputs"`
	Formats    ImageFormats                   `json:"formats,omitzero"`
	Components DdcolorImageColorizeComponents `json:"components,omitzero"`
}

// DdcolorImageColorizeInputs are the inputs of "ddcolor/image.colorize"; nil takes the default.
type DdcolorImageColorizeInputs struct {
	Images []Media `json:"images"`
}

// DdcolorImageColorizeComponents are the components of "ddcolor/image.colorize"; nil takes the default.
type DdcolorImageColorizeComponents struct {
	Model *Component `json:"model,omitempty"`
}

// DdcolorImageColorizeResult is the result of "ddcolor/image.colorize".
type DdcolorImageColorizeResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request DdcolorImageColorize
}

func (DdcolorImageColorize) kind() string { return "ddcolor/image.colorize" }

func (r DdcolorImageColorize) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (DdcolorImageColorize) newResult(r *Result) (*DdcolorImageColorizeResult, error) {
	result := &DdcolorImageColorizeResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// DepthAnything3ImageGeometry is a request of "depth_anything3/image.geometry".
type DepthAnything3ImageGeometry struct {
	Inputs     DepthAnything3ImageGeometryInputs     `json:"inputs"`
	Formats    RasterFormats                         `json:"formats,omitzero"`
	Components DepthAnything3ImageGeometryComponents `json:"components,omitzero"`
}

// DepthAnything3ImageGeometryInputs are the inputs of "depth_anything3/image.geometry"; nil takes the default.
type DepthAnything3ImageGeometryInputs struct {
	Images    []Media `json:"images"`
	InputSize *int    `json:"inputSize,omitempty"`
}

// DepthAnything3ImageGeometryComponents are the components of "depth_anything3/image.geometry"; nil takes the default.
type DepthAnything3ImageGeometryComponents struct {
	Model *Component `json:"model,omitempty"`
}

// DepthAnything3ImageGeometryResult is the result of "depth_anything3/image.geometry".
type DepthAnything3ImageGeometryResult struct {
	Confidence *Raster
	Depth      *Raster
	Intrinsics *Intrinsics
	Points     *Raster
	// Request is the request as run, with defaults and the seed filled in.
	Request DepthAnything3ImageGeometry
}

func (DepthAnything3ImageGeometry) kind() string { return "depth_anything3/image.geometry" }

func (r DepthAnything3ImageGeometry) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (DepthAnything3ImageGeometry) newResult(r *Result) (*DepthAnything3ImageGeometryResult, error) {
	result := &DepthAnything3ImageGeometryResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Confidence, _ = r.Outputs["confidence"].(*Raster)
	result.Depth, _ = r.Outputs["depth"].(*Raster)
	result.Intrinsics, _ = r.Outputs["intrinsics"].(*Intrinsics)
	result.Points, _ = r.Outputs["points"].(*Raster)
	return result, nil
}

// DepthAnything3VideoVideoGeometry is a request of "depth_anything3:video/video.geometry".
type DepthAnything3VideoVideoGeometry struct {
	Inputs     DepthAnything3VideoVideoGeometryInputs     `json:"inputs"`
	Formats    RasterFormats                              `json:"formats,omitzero"`
	Components DepthAnything3VideoVideoGeometryComponents `json:"components,omitzero"`
}

// DepthAnything3VideoVideoGeometryInputs are the inputs of "depth_anything3:video/video.geometry"; nil takes the default.
type DepthAnything3VideoVideoGeometryInputs struct {
	InputSize *int         `json:"inputSize,omitempty"`
	Videos    []VideoInput `json:"videos"`
	Window    *int         `json:"window,omitempty"`
}

// DepthAnything3VideoVideoGeometryComponents are the components of "depth_anything3:video/video.geometry"; nil takes the default.
type DepthAnything3VideoVideoGeometryComponents struct {
	Model *Component `json:"model,omitempty"`
}

// DepthAnything3VideoVideoGeometryResult is the result of "depth_anything3:video/video.geometry".
type DepthAnything3VideoVideoGeometryResult struct {
	Cameras *Cameras
	Depth   *Raster
	Points  *Raster
	// Request is the request as run, with defaults and the seed filled in.
	Request DepthAnything3VideoVideoGeometry
}

func (DepthAnything3VideoVideoGeometry) kind() string { return "depth_anything3:video/video.geometry" }

func (r DepthAnything3VideoVideoGeometry) encode() (json.RawMessage, error) {
	return withKind(r.kind(), r)
}

func (DepthAnything3VideoVideoGeometry) newResult(r *Result) (*DepthAnything3VideoVideoGeometryResult, error) {
	result := &DepthAnything3VideoVideoGeometryResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Cameras, _ = r.Outputs["cameras"].(*Cameras)
	result.Depth, _ = r.Outputs["depth"].(*Raster)
	result.Points, _ = r.Outputs["points"].(*Raster)
	return result, nil
}

// Dinov2ImageEmbed is a request of "dinov2/image.embed".
type Dinov2ImageEmbed struct {
	Inputs     Dinov2ImageEmbedInputs     `json:"inputs"`
	Formats    EmbeddingFormats           `json:"formats,omitzero"`
	Components Dinov2ImageEmbedComponents `json:"components,omitzero"`
}

// Dinov2ImageEmbedInputs are the inputs of "dinov2/image.embed"; nil takes the default.
type Dinov2ImageEmbedInputs struct {
	Images []Media `json:"images"`
}

// Dinov2ImageEmbedComponents are the components of "dinov2/image.embed"; nil takes the default.
type Dinov2ImageEmbedComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Dinov2ImageEmbedResult is the result of "dinov2/image.embed".
type Dinov2ImageEmbedResult struct {
	Embedding *Embedding
	// Request is the request as run, with defaults and the seed filled in.
	Request Dinov2ImageEmbed
}

func (Dinov2ImageEmbed) kind() string { return "dinov2/image.embed" }

func (r Dinov2ImageEmbed) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Dinov2ImageEmbed) newResult(r *Result) (*Dinov2ImageEmbedResult, error) {
	result := &Dinov2ImageEmbedResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Embedding, _ = r.Outputs["embedding"].(*Embedding)
	return result, nil
}

// DwposeImagePose is a request of "dwpose/image.pose".
type DwposeImagePose struct {
	Inputs     DwposeImagePoseInputs     `json:"inputs"`
	Formats    PosesFormats              `json:"formats,omitzero"`
	Components DwposeImagePoseComponents `json:"components,omitzero"`
}

// DwposeImagePoseInputs are the inputs of "dwpose/image.pose"; nil takes the default.
type DwposeImagePoseInputs struct {
	Boxes          []Box    `json:"boxes,omitempty"`
	DrawBody       *bool    `json:"drawBody,omitempty"`
	DrawFace       *bool    `json:"drawFace,omitempty"`
	DrawHands      *bool    `json:"drawHands,omitempty"`
	Images         []Media  `json:"images"`
	ScoreThreshold *float64 `json:"scoreThreshold,omitempty"`
}

// DwposeImagePoseComponents are the components of "dwpose/image.pose"; nil takes the default.
type DwposeImagePoseComponents struct {
	Model *Component `json:"model,omitempty"`
}

// DwposeImagePoseResult is the result of "dwpose/image.pose".
type DwposeImagePoseResult struct {
	Image *Image
	Poses *Poses
	// Request is the request as run, with defaults and the seed filled in.
	Request DwposeImagePose
}

func (DwposeImagePose) kind() string { return "dwpose/image.pose" }

func (r DwposeImagePose) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (DwposeImagePose) newResult(r *Result) (*DwposeImagePoseResult, error) {
	result := &DwposeImagePoseResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Poses, _ = r.Outputs["poses"].(*Poses)
	return result, nil
}

// FgtVideoInpaint is a request of "fgt/video.inpaint".
type FgtVideoInpaint struct {
	Inputs     FgtVideoInpaintInputs     `json:"inputs"`
	Formats    VideoFormats              `json:"formats,omitzero"`
	Components FgtVideoInpaintComponents `json:"components,omitzero"`
}

// FgtVideoInpaintInputs are the inputs of "fgt/video.inpaint"; nil takes the default.
type FgtVideoInpaintInputs struct {
	MaskGrow *int         `json:"maskGrow,omitempty"`
	Masks    []VideoInput `json:"masks"`
	TrackIds []int        `json:"trackIds,omitempty"`
	Videos   []VideoInput `json:"videos"`
}

// FgtVideoInpaintComponents are the components of "fgt/video.inpaint"; nil takes the default.
type FgtVideoInpaintComponents struct {
	FlowModel *Component `json:"flowModel,omitempty"`
	Model     *Component `json:"model,omitempty"`
}

// FgtVideoInpaintResult is the result of "fgt/video.inpaint". Only the outputs of its formats are set.
type FgtVideoInpaintResult struct {
	// Audio is set with Formats.Audio.
	Audio *Audio
	// Frames is set with Formats.Frames, or Formats.Images.
	Frames *Images
	// Image is set with Formats.Image and Formats.Frame.
	Image *Image
	// Video is set with Formats.Video, the default, or Formats.Frames.
	Video *Video
	// Request is the request as run, with defaults and the seed filled in.
	Request FgtVideoInpaint
}

func (FgtVideoInpaint) kind() string { return "fgt/video.inpaint" }

func (r FgtVideoInpaint) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (FgtVideoInpaint) newResult(r *Result) (*FgtVideoInpaintResult, error) {
	result := &FgtVideoInpaintResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	result.Frames, _ = r.Outputs["frames"].(*Images)
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// Fibo2ImageEdit is a request of "fibo2/image.edit".
type Fibo2ImageEdit struct {
	Inputs     Fibo2ImageEditInputs     `json:"inputs"`
	Formats    ImageFormats             `json:"formats,omitzero"`
	Components Fibo2ImageEditComponents `json:"components,omitzero"`
}

// Fibo2ImageEditInputs are the inputs of "fibo2/image.edit"; nil takes the default.
type Fibo2ImageEditInputs struct {
	CFGScale       *float64 `json:"cfgScale,omitempty"`
	Eta            *float64 `json:"eta,omitempty"`
	Height         int      `json:"height"`
	Images         []Media  `json:"images"`
	NegativePrompt *string  `json:"negativePrompt,omitempty"`
	Prompt         string   `json:"prompt"`
	Sampler        *string  `json:"sampler,omitempty"`
	Scheduler      *string  `json:"scheduler,omitempty"`
	Seed           *int64   `json:"seed,omitempty"`
	Shift          *float64 `json:"shift,omitempty"`
	Steps          *int     `json:"steps,omitempty"`
	Width          int      `json:"width"`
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
	Formats    ImageFormats                 `json:"formats,omitzero"`
	Components Fibo2ImageGenerateComponents `json:"components,omitzero"`
}

// Fibo2ImageGenerateInputs are the inputs of "fibo2/image.generate"; nil takes the default.
type Fibo2ImageGenerateInputs struct {
	CFGScale       *float64 `json:"cfgScale,omitempty"`
	Eta            *float64 `json:"eta,omitempty"`
	Height         int      `json:"height"`
	NegativePrompt *string  `json:"negativePrompt,omitempty"`
	Prompt         string   `json:"prompt"`
	Sampler        *string  `json:"sampler,omitempty"`
	Scheduler      *string  `json:"scheduler,omitempty"`
	Seed           *int64   `json:"seed,omitempty"`
	Shift          *float64 `json:"shift,omitempty"`
	Steps          *int     `json:"steps,omitempty"`
	Width          int      `json:"width"`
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
	Formats    AudioFormats                    `json:"formats,omitzero"`
	Components FishDrama3AudioSpeechComponents `json:"components,omitzero"`
}

// FishDrama3AudioSpeechInputs are the inputs of "fish_drama3/audio.speech"; nil takes the default.
type FishDrama3AudioSpeechInputs struct {
	MaxFrames         *int             `json:"maxFrames,omitempty"`
	PreviousTakes     []Take           `json:"previousTakes,omitempty"`
	Prompt            string           `json:"prompt"`
	References        []VoiceReference `json:"references,omitempty"`
	Seed              *int64           `json:"seed,omitempty"`
	ShortenLongPauses *bool            `json:"shortenLongPauses,omitempty"`
	Temperature       *float64         `json:"temperature,omitempty"`
	TopK              *int             `json:"topK,omitempty"`
	TopP              *float64         `json:"topP,omitempty"`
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
	Formats    ImageFormats             `json:"formats,omitzero"`
	Components Flux3ImageEditComponents `json:"components,omitzero"`
}

// Flux3ImageEditInputs are the inputs of "flux3/image.edit"; nil takes the default.
type Flux3ImageEditInputs struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Eta       *float64 `json:"eta,omitempty"`
	Height    int      `json:"height"`
	Images    []Media  `json:"images"`
	Prompt    string   `json:"prompt"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Shift     *float64 `json:"shift,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
	Width     int      `json:"width"`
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
	Formats    ImageFormats                 `json:"formats,omitzero"`
	Components Flux3ImageGenerateComponents `json:"components,omitzero"`
}

// Flux3ImageGenerateInputs are the inputs of "flux3/image.generate"; nil takes the default.
type Flux3ImageGenerateInputs struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Eta       *float64 `json:"eta,omitempty"`
	Height    int      `json:"height"`
	Prompt    string   `json:"prompt"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Shift     *float64 `json:"shift,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
	Width     int      `json:"width"`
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

// GitImageCaption is a request of "git/image.caption".
type GitImageCaption struct {
	Inputs     GitImageCaptionInputs     `json:"inputs"`
	Formats    CaptionFormats            `json:"formats,omitzero"`
	Components GitImageCaptionComponents `json:"components,omitzero"`
}

// GitImageCaptionInputs are the inputs of "git/image.caption"; nil takes the default.
type GitImageCaptionInputs struct {
	Images []Media `json:"images"`
}

// GitImageCaptionComponents are the components of "git/image.caption"; nil takes the default.
type GitImageCaptionComponents struct {
	Model *Component `json:"model,omitempty"`
}

// GitImageCaptionResult is the result of "git/image.caption".
type GitImageCaptionResult struct {
	Caption *Caption
	// Request is the request as run, with defaults and the seed filled in.
	Request GitImageCaption
}

func (GitImageCaption) kind() string { return "git/image.caption" }

func (r GitImageCaption) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (GitImageCaption) newResult(r *Result) (*GitImageCaptionResult, error) {
	result := &GitImageCaptionResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Caption, _ = r.Outputs["caption"].(*Caption)
	return result, nil
}

// GitVatexVideoCaption is a request of "git:vatex/video.caption".
type GitVatexVideoCaption struct {
	Inputs     GitVatexVideoCaptionInputs     `json:"inputs"`
	Formats    CaptionFormats                 `json:"formats,omitzero"`
	Components GitVatexVideoCaptionComponents `json:"components,omitzero"`
}

// GitVatexVideoCaptionInputs are the inputs of "git:vatex/video.caption"; nil takes the default.
type GitVatexVideoCaptionInputs struct {
	Videos []VideoInput `json:"videos"`
}

// GitVatexVideoCaptionComponents are the components of "git:vatex/video.caption"; nil takes the default.
type GitVatexVideoCaptionComponents struct {
	Model *Component `json:"model,omitempty"`
}

// GitVatexVideoCaptionResult is the result of "git:vatex/video.caption".
type GitVatexVideoCaptionResult struct {
	Caption *Caption
	// Request is the request as run, with defaults and the seed filled in.
	Request GitVatexVideoCaption
}

func (GitVatexVideoCaption) kind() string { return "git:vatex/video.caption" }

func (r GitVatexVideoCaption) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (GitVatexVideoCaption) newResult(r *Result) (*GitVatexVideoCaptionResult, error) {
	result := &GitVatexVideoCaptionResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Caption, _ = r.Outputs["caption"].(*Caption)
	return result, nil
}

// HtdemucsAudioSeparate is a request of "htdemucs/audio.separate".
type HtdemucsAudioSeparate struct {
	Inputs     HtdemucsAudioSeparateInputs     `json:"inputs"`
	Formats    AudioFormats                    `json:"formats,omitzero"`
	Components HtdemucsAudioSeparateComponents `json:"components,omitzero"`
}

// HtdemucsAudioSeparateInputs are the inputs of "htdemucs/audio.separate"; nil takes the default.
type HtdemucsAudioSeparateInputs struct {
	Audios []Media `json:"audios"`
}

// HtdemucsAudioSeparateComponents are the components of "htdemucs/audio.separate"; nil takes the default.
type HtdemucsAudioSeparateComponents struct {
	Model *Component `json:"model,omitempty"`
}

// HtdemucsAudioSeparateResult is the result of "htdemucs/audio.separate".
type HtdemucsAudioSeparateResult struct {
	Bass   *Audio
	Drums  *Audio
	Other  *Audio
	Vocals *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request HtdemucsAudioSeparate
}

func (HtdemucsAudioSeparate) kind() string { return "htdemucs/audio.separate" }

func (r HtdemucsAudioSeparate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (HtdemucsAudioSeparate) newResult(r *Result) (*HtdemucsAudioSeparateResult, error) {
	result := &HtdemucsAudioSeparateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Bass, _ = r.Outputs["bass"].(*Audio)
	result.Drums, _ = r.Outputs["drums"].(*Audio)
	result.Other, _ = r.Outputs["other"].(*Audio)
	result.Vocals, _ = r.Outputs["vocals"].(*Audio)
	return result, nil
}

// Ideogram4ImageGenerate is a request of "ideogram4/image.generate".
type Ideogram4ImageGenerate struct {
	Inputs     Ideogram4ImageGenerateInputs     `json:"inputs"`
	Formats    ImageFormats                     `json:"formats,omitzero"`
	Components Ideogram4ImageGenerateComponents `json:"components,omitzero"`
}

// Ideogram4ImageGenerateInputs are the inputs of "ideogram4/image.generate"; nil takes the default.
type Ideogram4ImageGenerateInputs struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Eta       *float64 `json:"eta,omitempty"`
	Height    int      `json:"height"`
	Prompt    string   `json:"prompt"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Shift     *float64 `json:"shift,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
	Width     int      `json:"width"`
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
	Formats    AudioFormats                    `json:"formats,omitzero"`
	Components IrodoriTtsAudioSpeechComponents `json:"components,omitzero"`
}

// IrodoriTtsAudioSpeechInputs are the inputs of "irodori_tts/audio.speech"; nil takes the default.
type IrodoriTtsAudioSpeechInputs struct {
	CaptionCFGScale *float64         `json:"captionCfgScale,omitempty"`
	CFGMaxT         *float64         `json:"cfgMaxT,omitempty"`
	CFGMinT         *float64         `json:"cfgMinT,omitempty"`
	CFGMode         *string          `json:"cfgMode,omitempty"`
	Duration        *float64         `json:"duration,omitempty"`
	DurationScale   *float64         `json:"durationScale,omitempty"`
	Instruct        *string          `json:"instruct,omitempty"`
	Prompt          string           `json:"prompt"`
	References      []VoiceReference `json:"references,omitempty"`
	Scheduler       *string          `json:"scheduler,omitempty"`
	Seed            *int64           `json:"seed,omitempty"`
	SpeakerCFGScale *float64         `json:"speakerCfgScale,omitempty"`
	Steps           *int             `json:"steps,omitempty"`
	SwayCoefficient *float64         `json:"swayCoefficient,omitempty"`
	TextCFGScale    *float64         `json:"textCfgScale,omitempty"`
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
	Formats    ImageFormats                           `json:"formats,omitzero"`
	Components KandinskyImagesrImageUpscaleComponents `json:"components,omitzero"`
}

// KandinskyImagesrImageUpscaleInputs are the inputs of "kandinsky_imagesr/image.upscale"; nil takes the default.
type KandinskyImagesrImageUpscaleInputs struct {
	Images []Media `json:"images"`
	Scale  *int    `json:"scale,omitempty"`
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
	Formats    ImageFormats                 `json:"formats,omitzero"`
	Components Krea2ImageGenerateComponents `json:"components,omitzero"`
}

// Krea2ImageGenerateInputs are the inputs of "krea2/image.generate"; nil takes the default.
type Krea2ImageGenerateInputs struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Eta       *float64 `json:"eta,omitempty"`
	Height    int      `json:"height"`
	Prompt    string   `json:"prompt"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Shift     *float64 `json:"shift,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
	Width     int      `json:"width"`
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

// LamaImageInpaint is a request of "lama/image.inpaint".
type LamaImageInpaint struct {
	Inputs     LamaImageInpaintInputs     `json:"inputs"`
	Formats    ImageFormats               `json:"formats,omitzero"`
	Components LamaImageInpaintComponents `json:"components,omitzero"`
}

// LamaImageInpaintInputs are the inputs of "lama/image.inpaint"; nil takes the default.
type LamaImageInpaintInputs struct {
	CropPadding *int    `json:"cropPadding,omitempty"`
	Images      []Media `json:"images"`
	Masks       []Media `json:"masks"`
}

// LamaImageInpaintComponents are the components of "lama/image.inpaint"; nil takes the default.
type LamaImageInpaintComponents struct {
	Model *Component `json:"model,omitempty"`
}

// LamaImageInpaintResult is the result of "lama/image.inpaint".
type LamaImageInpaintResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request LamaImageInpaint
}

func (LamaImageInpaint) kind() string { return "lama/image.inpaint" }

func (r LamaImageInpaint) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (LamaImageInpaint) newResult(r *Result) (*LamaImageInpaintResult, error) {
	result := &LamaImageInpaintResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// Ltx2VideoGenerate is a request of "ltx2/video.generate".
type Ltx2VideoGenerate struct {
	Inputs     Ltx2VideoGenerateInputs     `json:"inputs"`
	Formats    VideoFormats                `json:"formats,omitzero"`
	Components Ltx2VideoGenerateComponents `json:"components,omitzero"`
}

// Ltx2VideoGenerateInputs are the inputs of "ltx2/video.generate"; nil takes the default.
type Ltx2VideoGenerateInputs struct {
	CFGScale       *float64 `json:"cfgScale,omitempty"`
	Duration       *float64 `json:"duration,omitempty"`
	Eta            *float64 `json:"eta,omitempty"`
	FPS            *int     `json:"fps,omitempty"`
	Height         int      `json:"height"`
	ImageStrength  *float64 `json:"imageStrength,omitempty"`
	Images         []Media  `json:"images,omitempty"`
	Length         *int     `json:"length,omitempty"`
	NegativePrompt *string  `json:"negativePrompt,omitempty"`
	Prompt         string   `json:"prompt"`
	Sampler        *string  `json:"sampler,omitempty"`
	Scheduler      *string  `json:"scheduler,omitempty"`
	Seed           *int64   `json:"seed,omitempty"`
	Steps          *int     `json:"steps,omitempty"`
	Width          int      `json:"width"`
}

// Ltx2VideoGenerateComponents are the components of "ltx2/video.generate"; nil takes the default.
type Ltx2VideoGenerateComponents struct {
	AudioVAE             *Component          `json:"audioVae,omitempty"`
	DiffusionModel       *ComponentWithLoras `json:"diffusionModel,omitempty"`
	EmbeddingsConnectors *Component          `json:"embeddingsConnectors,omitempty"`
	LLM                  *Component          `json:"llm,omitempty"`
	VAE                  *Component          `json:"vae,omitempty"`
}

// Ltx2VideoGenerateResult is the result of "ltx2/video.generate". Only the outputs of its formats are set.
type Ltx2VideoGenerateResult struct {
	// Audio is set with Formats.Audio.
	Audio *Audio
	// Frames is set with Formats.Frames, or Formats.Images.
	Frames *Images
	// Image is set with Formats.Image and Formats.Frame.
	Image *Image
	// Video is set with Formats.Video, the default, or Formats.Frames.
	Video *Video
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
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// Ltx2BaseVideoGenerate is a request of "ltx2:base/video.generate".
type Ltx2BaseVideoGenerate struct {
	Inputs     Ltx2BaseVideoGenerateInputs     `json:"inputs"`
	Formats    VideoFormats                    `json:"formats,omitzero"`
	Components Ltx2BaseVideoGenerateComponents `json:"components,omitzero"`
}

// Ltx2BaseVideoGenerateInputs are the inputs of "ltx2:base/video.generate"; nil takes the default.
type Ltx2BaseVideoGenerateInputs struct {
	CFGScale       *float64 `json:"cfgScale,omitempty"`
	Duration       *float64 `json:"duration,omitempty"`
	Eta            *float64 `json:"eta,omitempty"`
	FPS            *int     `json:"fps,omitempty"`
	Height         int      `json:"height"`
	ImageStrength  *float64 `json:"imageStrength,omitempty"`
	Images         []Media  `json:"images,omitempty"`
	Length         *int     `json:"length,omitempty"`
	NegativePrompt *string  `json:"negativePrompt,omitempty"`
	Prompt         string   `json:"prompt"`
	Sampler        *string  `json:"sampler,omitempty"`
	Scheduler      *string  `json:"scheduler,omitempty"`
	Seed           *int64   `json:"seed,omitempty"`
	Shift          *float64 `json:"shift,omitempty"`
	Steps          *int     `json:"steps,omitempty"`
	Width          int      `json:"width"`
}

// Ltx2BaseVideoGenerateComponents are the components of "ltx2:base/video.generate"; nil takes the default.
type Ltx2BaseVideoGenerateComponents struct {
	AudioVAE             *Component          `json:"audioVae,omitempty"`
	DiffusionModel       *ComponentWithLoras `json:"diffusionModel,omitempty"`
	EmbeddingsConnectors *Component          `json:"embeddingsConnectors,omitempty"`
	LLM                  *Component          `json:"llm,omitempty"`
	VAE                  *Component          `json:"vae,omitempty"`
}

// Ltx2BaseVideoGenerateResult is the result of "ltx2:base/video.generate". Only the outputs of its formats are set.
type Ltx2BaseVideoGenerateResult struct {
	// Audio is set with Formats.Audio.
	Audio *Audio
	// Frames is set with Formats.Frames, or Formats.Images.
	Frames *Images
	// Image is set with Formats.Image and Formats.Frame.
	Image *Image
	// Video is set with Formats.Video, the default, or Formats.Frames.
	Video *Video
	// Request is the request as run, with defaults and the seed filled in.
	Request Ltx2BaseVideoGenerate
}

func (Ltx2BaseVideoGenerate) kind() string { return "ltx2:base/video.generate" }

func (r Ltx2BaseVideoGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Ltx2BaseVideoGenerate) newResult(r *Result) (*Ltx2BaseVideoGenerateResult, error) {
	result := &Ltx2BaseVideoGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	result.Frames, _ = r.Outputs["frames"].(*Images)
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// Meanvc2AudioRevoice is a request of "meanvc2/audio.revoice".
type Meanvc2AudioRevoice struct {
	Inputs     Meanvc2AudioRevoiceInputs     `json:"inputs"`
	Formats    AudioFormats                  `json:"formats,omitzero"`
	Components Meanvc2AudioRevoiceComponents `json:"components,omitzero"`
}

// Meanvc2AudioRevoiceInputs are the inputs of "meanvc2/audio.revoice"; nil takes the default.
type Meanvc2AudioRevoiceInputs struct {
	Audios     []Media          `json:"audios"`
	References []VoiceReference `json:"references"`
	Seed       *int64           `json:"seed,omitempty"`
}

// Meanvc2AudioRevoiceComponents are the components of "meanvc2/audio.revoice"; nil takes the default.
type Meanvc2AudioRevoiceComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Meanvc2AudioRevoiceResult is the result of "meanvc2/audio.revoice".
type Meanvc2AudioRevoiceResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request Meanvc2AudioRevoice
}

func (Meanvc2AudioRevoice) kind() string { return "meanvc2/audio.revoice" }

func (r Meanvc2AudioRevoice) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Meanvc2AudioRevoice) newResult(r *Result) (*Meanvc2AudioRevoiceResult, error) {
	result := &Meanvc2AudioRevoiceResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// MinimaxH3VideoGenerate is a request of "minimax_h3/video.generate".
type MinimaxH3VideoGenerate struct {
	Inputs     MinimaxH3VideoGenerateInputs     `json:"inputs"`
	Formats    VideoFormats                     `json:"formats,omitzero"`
	Components MinimaxH3VideoGenerateComponents `json:"components,omitzero"`
}

// MinimaxH3VideoGenerateInputs are the inputs of "minimax_h3/video.generate"; nil takes the default.
type MinimaxH3VideoGenerateInputs struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Duration  *float64 `json:"duration,omitempty"`
	Eta       *float64 `json:"eta,omitempty"`
	FPS       *int     `json:"fps,omitempty"`
	Height    int      `json:"height"`
	Images    []Media  `json:"images,omitempty"`
	Length    *int     `json:"length,omitempty"`
	Prompt    string   `json:"prompt"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Shift     *float64 `json:"shift,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
	Width     int      `json:"width"`
}

// MinimaxH3VideoGenerateComponents are the components of "minimax_h3/video.generate"; nil takes the default.
type MinimaxH3VideoGenerateComponents struct {
	AudioVAE       *Component          `json:"audioVae,omitempty"`
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *ComponentWithLoras `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// MinimaxH3VideoGenerateResult is the result of "minimax_h3/video.generate". Only the outputs of its formats are set.
type MinimaxH3VideoGenerateResult struct {
	// Audio is set with Formats.Audio.
	Audio *Audio
	// Frames is set with Formats.Frames, or Formats.Images.
	Frames *Images
	// Image is set with Formats.Image and Formats.Frame.
	Image *Image
	// Video is set with Formats.Video, the default, or Formats.Frames.
	Video *Video
	// Request is the request as run, with defaults and the seed filled in.
	Request MinimaxH3VideoGenerate
}

func (MinimaxH3VideoGenerate) kind() string { return "minimax_h3/video.generate" }

func (r MinimaxH3VideoGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (MinimaxH3VideoGenerate) newResult(r *Result) (*MinimaxH3VideoGenerateResult, error) {
	result := &MinimaxH3VideoGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	result.Frames, _ = r.Outputs["frames"].(*Images)
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// MinimaxH3BaseVideoGenerate is a request of "minimax_h3:base/video.generate".
type MinimaxH3BaseVideoGenerate struct {
	Inputs     MinimaxH3BaseVideoGenerateInputs     `json:"inputs"`
	Formats    VideoFormats                         `json:"formats,omitzero"`
	Components MinimaxH3BaseVideoGenerateComponents `json:"components,omitzero"`
}

// MinimaxH3BaseVideoGenerateInputs are the inputs of "minimax_h3:base/video.generate"; nil takes the default.
type MinimaxH3BaseVideoGenerateInputs struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Duration  *float64 `json:"duration,omitempty"`
	Eta       *float64 `json:"eta,omitempty"`
	FPS       *int     `json:"fps,omitempty"`
	Height    int      `json:"height"`
	Images    []Media  `json:"images,omitempty"`
	Length    *int     `json:"length,omitempty"`
	Prompt    string   `json:"prompt"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Shift     *float64 `json:"shift,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
	Width     int      `json:"width"`
}

// MinimaxH3BaseVideoGenerateComponents are the components of "minimax_h3:base/video.generate"; nil takes the default.
type MinimaxH3BaseVideoGenerateComponents struct {
	AudioVAE       *Component          `json:"audioVae,omitempty"`
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *ComponentWithLoras `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// MinimaxH3BaseVideoGenerateResult is the result of "minimax_h3:base/video.generate". Only the outputs of its formats are set.
type MinimaxH3BaseVideoGenerateResult struct {
	// Audio is set with Formats.Audio.
	Audio *Audio
	// Frames is set with Formats.Frames, or Formats.Images.
	Frames *Images
	// Image is set with Formats.Image and Formats.Frame.
	Image *Image
	// Video is set with Formats.Video, the default, or Formats.Frames.
	Video *Video
	// Request is the request as run, with defaults and the seed filled in.
	Request MinimaxH3BaseVideoGenerate
}

func (MinimaxH3BaseVideoGenerate) kind() string { return "minimax_h3:base/video.generate" }

func (r MinimaxH3BaseVideoGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (MinimaxH3BaseVideoGenerate) newResult(r *Result) (*MinimaxH3BaseVideoGenerateResult, error) {
	result := &MinimaxH3BaseVideoGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	result.Frames, _ = r.Outputs["frames"].(*Images)
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// MinimaxH3Ref2vaVideoGenerate is a request of "minimax_h3:ref2va/video.generate".
type MinimaxH3Ref2vaVideoGenerate struct {
	Inputs     MinimaxH3Ref2vaVideoGenerateInputs     `json:"inputs"`
	Formats    VideoFormats                           `json:"formats,omitzero"`
	Components MinimaxH3Ref2vaVideoGenerateComponents `json:"components,omitzero"`
}

// MinimaxH3Ref2vaVideoGenerateInputs are the inputs of "minimax_h3:ref2va/video.generate"; nil takes the default.
type MinimaxH3Ref2vaVideoGenerateInputs struct {
	Audios       []Media      `json:"audios,omitempty"`
	CFGScale     *float64     `json:"cfgScale,omitempty"`
	Duration     *float64     `json:"duration,omitempty"`
	Eta          *float64     `json:"eta,omitempty"`
	FPS          *int         `json:"fps,omitempty"`
	GuideAudios  []GuideMedia `json:"guideAudios,omitempty"`
	GuideImages  []GuideMedia `json:"guideImages,omitempty"`
	Height       int          `json:"height"`
	Images       []Media      `json:"images,omitempty"`
	Length       *int         `json:"length,omitempty"`
	Prompt       string       `json:"prompt"`
	RefImageSize *string      `json:"refImageSize,omitempty"`
	Sampler      *string      `json:"sampler,omitempty"`
	Scheduler    *string      `json:"scheduler,omitempty"`
	Seed         *int64       `json:"seed,omitempty"`
	Shift        *float64     `json:"shift,omitempty"`
	Steps        *int         `json:"steps,omitempty"`
	Videos       []VideoInput `json:"videos,omitempty"`
	Width        int          `json:"width"`
}

// MinimaxH3Ref2vaVideoGenerateComponents are the components of "minimax_h3:ref2va/video.generate"; nil takes the default.
type MinimaxH3Ref2vaVideoGenerateComponents struct {
	AudioVAE       *Component          `json:"audioVae,omitempty"`
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *ComponentWithLoras `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// MinimaxH3Ref2vaVideoGenerateResult is the result of "minimax_h3:ref2va/video.generate". Only the outputs of its formats are set.
type MinimaxH3Ref2vaVideoGenerateResult struct {
	// Audio is set with Formats.Audio.
	Audio *Audio
	// Frames is set with Formats.Frames, or Formats.Images.
	Frames *Images
	// Image is set with Formats.Image and Formats.Frame.
	Image *Image
	// Video is set with Formats.Video, the default, or Formats.Frames.
	Video *Video
	// Request is the request as run, with defaults and the seed filled in.
	Request MinimaxH3Ref2vaVideoGenerate
}

func (MinimaxH3Ref2vaVideoGenerate) kind() string { return "minimax_h3:ref2va/video.generate" }

func (r MinimaxH3Ref2vaVideoGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (MinimaxH3Ref2vaVideoGenerate) newResult(r *Result) (*MinimaxH3Ref2vaVideoGenerateResult, error) {
	result := &MinimaxH3Ref2vaVideoGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	result.Frames, _ = r.Outputs["frames"].(*Images)
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// MinimaxH3Ref2vaBaseVideoGenerate is a request of "minimax_h3:ref2va_base/video.generate".
type MinimaxH3Ref2vaBaseVideoGenerate struct {
	Inputs     MinimaxH3Ref2vaBaseVideoGenerateInputs     `json:"inputs"`
	Formats    VideoFormats                               `json:"formats,omitzero"`
	Components MinimaxH3Ref2vaBaseVideoGenerateComponents `json:"components,omitzero"`
}

// MinimaxH3Ref2vaBaseVideoGenerateInputs are the inputs of "minimax_h3:ref2va_base/video.generate"; nil takes the default.
type MinimaxH3Ref2vaBaseVideoGenerateInputs struct {
	Audios       []Media      `json:"audios,omitempty"`
	CFGScale     *float64     `json:"cfgScale,omitempty"`
	Duration     *float64     `json:"duration,omitempty"`
	Eta          *float64     `json:"eta,omitempty"`
	FPS          *int         `json:"fps,omitempty"`
	GuideAudios  []GuideMedia `json:"guideAudios,omitempty"`
	GuideImages  []GuideMedia `json:"guideImages,omitempty"`
	Height       int          `json:"height"`
	Images       []Media      `json:"images,omitempty"`
	Length       *int         `json:"length,omitempty"`
	Prompt       string       `json:"prompt"`
	RefImageSize *string      `json:"refImageSize,omitempty"`
	Sampler      *string      `json:"sampler,omitempty"`
	Scheduler    *string      `json:"scheduler,omitempty"`
	Seed         *int64       `json:"seed,omitempty"`
	Shift        *float64     `json:"shift,omitempty"`
	Steps        *int         `json:"steps,omitempty"`
	Videos       []VideoInput `json:"videos,omitempty"`
	Width        int          `json:"width"`
}

// MinimaxH3Ref2vaBaseVideoGenerateComponents are the components of "minimax_h3:ref2va_base/video.generate"; nil takes the default.
type MinimaxH3Ref2vaBaseVideoGenerateComponents struct {
	AudioVAE       *Component          `json:"audioVae,omitempty"`
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *ComponentWithLoras `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// MinimaxH3Ref2vaBaseVideoGenerateResult is the result of "minimax_h3:ref2va_base/video.generate". Only the outputs of its formats are set.
type MinimaxH3Ref2vaBaseVideoGenerateResult struct {
	// Audio is set with Formats.Audio.
	Audio *Audio
	// Frames is set with Formats.Frames, or Formats.Images.
	Frames *Images
	// Image is set with Formats.Image and Formats.Frame.
	Image *Image
	// Video is set with Formats.Video, the default, or Formats.Frames.
	Video *Video
	// Request is the request as run, with defaults and the seed filled in.
	Request MinimaxH3Ref2vaBaseVideoGenerate
}

func (MinimaxH3Ref2vaBaseVideoGenerate) kind() string { return "minimax_h3:ref2va_base/video.generate" }

func (r MinimaxH3Ref2vaBaseVideoGenerate) encode() (json.RawMessage, error) {
	return withKind(r.kind(), r)
}

func (MinimaxH3Ref2vaBaseVideoGenerate) newResult(r *Result) (*MinimaxH3Ref2vaBaseVideoGenerateResult, error) {
	result := &MinimaxH3Ref2vaBaseVideoGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	result.Frames, _ = r.Outputs["frames"].(*Images)
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// MinimaxH3ImageImageEdit is a request of "minimax_h3_image/image.edit".
type MinimaxH3ImageImageEdit struct {
	Inputs     MinimaxH3ImageImageEditInputs     `json:"inputs"`
	Formats    ImageFormats                      `json:"formats,omitzero"`
	Components MinimaxH3ImageImageEditComponents `json:"components,omitzero"`
}

// MinimaxH3ImageImageEditInputs are the inputs of "minimax_h3_image/image.edit"; nil takes the default.
type MinimaxH3ImageImageEditInputs struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Height    int      `json:"height"`
	Images    []Media  `json:"images"`
	Prompt    string   `json:"prompt"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
	Width     int      `json:"width"`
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

// MinimaxMusic3AudioGenerate is a request of "minimax_music3/audio.generate".
type MinimaxMusic3AudioGenerate struct {
	Inputs     MinimaxMusic3AudioGenerateInputs     `json:"inputs"`
	Formats    AudioFormats                         `json:"formats,omitzero"`
	Components MinimaxMusic3AudioGenerateComponents `json:"components,omitzero"`
}

// MinimaxMusic3AudioGenerateInputs are the inputs of "minimax_music3/audio.generate"; nil takes the default.
type MinimaxMusic3AudioGenerateInputs struct {
	ArCFGScale  *float64 `json:"arCfgScale,omitempty"`
	CFGScale    *float64 `json:"cfgScale,omitempty"`
	Lyrics      string   `json:"lyrics"`
	MaxDuration *float64 `json:"maxDuration,omitempty"`
	Prompt      string   `json:"prompt"`
	Seed        *int64   `json:"seed,omitempty"`
	Steps       *int     `json:"steps,omitempty"`
	TopK        *int     `json:"topK,omitempty"`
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

// Moge2ImageGeometry is a request of "moge2/image.geometry".
type Moge2ImageGeometry struct {
	Inputs     Moge2ImageGeometryInputs     `json:"inputs"`
	Formats    RasterFormats                `json:"formats,omitzero"`
	Components Moge2ImageGeometryComponents `json:"components,omitzero"`
}

// Moge2ImageGeometryInputs are the inputs of "moge2/image.geometry"; nil takes the default.
type Moge2ImageGeometryInputs struct {
	Images []Media `json:"images"`
	Tokens *int    `json:"tokens,omitempty"`
}

// Moge2ImageGeometryComponents are the components of "moge2/image.geometry"; nil takes the default.
type Moge2ImageGeometryComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Moge2ImageGeometryResult is the result of "moge2/image.geometry".
type Moge2ImageGeometryResult struct {
	Depth      *Raster
	Intrinsics *Intrinsics
	Mask       *Image
	Normal     *Raster
	Points     *Raster
	// Request is the request as run, with defaults and the seed filled in.
	Request Moge2ImageGeometry
}

func (Moge2ImageGeometry) kind() string { return "moge2/image.geometry" }

func (r Moge2ImageGeometry) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Moge2ImageGeometry) newResult(r *Result) (*Moge2ImageGeometryResult, error) {
	result := &Moge2ImageGeometryResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Depth, _ = r.Outputs["depth"].(*Raster)
	result.Intrinsics, _ = r.Outputs["intrinsics"].(*Intrinsics)
	result.Mask, _ = r.Outputs["mask"].(*Image)
	result.Normal, _ = r.Outputs["normal"].(*Raster)
	result.Points, _ = r.Outputs["points"].(*Raster)
	return result, nil
}

// Moge3ImageGeometry is a request of "moge3/image.geometry".
type Moge3ImageGeometry struct {
	Inputs     Moge3ImageGeometryInputs     `json:"inputs"`
	Formats    RasterFormats                `json:"formats,omitzero"`
	Components Moge3ImageGeometryComponents `json:"components,omitzero"`
}

// Moge3ImageGeometryInputs are the inputs of "moge3/image.geometry"; nil takes the default.
type Moge3ImageGeometryInputs struct {
	Images      []Media `json:"images"`
	RefineSteps *int    `json:"refineSteps,omitempty"`
	Tokens      *int    `json:"tokens,omitempty"`
}

// Moge3ImageGeometryComponents are the components of "moge3/image.geometry"; nil takes the default.
type Moge3ImageGeometryComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Moge3ImageGeometryResult is the result of "moge3/image.geometry".
type Moge3ImageGeometryResult struct {
	Depth      *Raster
	Intrinsics *Intrinsics
	Mask       *Image
	Normal     *Raster
	Points     *Raster
	// Request is the request as run, with defaults and the seed filled in.
	Request Moge3ImageGeometry
}

func (Moge3ImageGeometry) kind() string { return "moge3/image.geometry" }

func (r Moge3ImageGeometry) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Moge3ImageGeometry) newResult(r *Result) (*Moge3ImageGeometryResult, error) {
	result := &Moge3ImageGeometryResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Depth, _ = r.Outputs["depth"].(*Raster)
	result.Intrinsics, _ = r.Outputs["intrinsics"].(*Intrinsics)
	result.Mask, _ = r.Outputs["mask"].(*Image)
	result.Normal, _ = r.Outputs["normal"].(*Raster)
	result.Points, _ = r.Outputs["points"].(*Raster)
	return result, nil
}

// MossImageImageGenerate is a request of "moss_image/image.generate".
type MossImageImageGenerate struct {
	Inputs     MossImageImageGenerateInputs     `json:"inputs"`
	Formats    ImageFormats                     `json:"formats,omitzero"`
	Components MossImageImageGenerateComponents `json:"components,omitzero"`
}

// MossImageImageGenerateInputs are the inputs of "moss_image/image.generate"; nil takes the default.
type MossImageImageGenerateInputs struct {
	CFGScale       *float64 `json:"cfgScale,omitempty"`
	Eta            *float64 `json:"eta,omitempty"`
	Height         int      `json:"height"`
	NegativePrompt *string  `json:"negativePrompt,omitempty"`
	Prompt         string   `json:"prompt"`
	Sampler        *string  `json:"sampler,omitempty"`
	Scheduler      *string  `json:"scheduler,omitempty"`
	Seed           *int64   `json:"seed,omitempty"`
	Shift          *float64 `json:"shift,omitempty"`
	Steps          *int     `json:"steps,omitempty"`
	Width          int      `json:"width"`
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
	Formats    AudioFormats                           `json:"formats,omitzero"`
	Components MossSoundeffectAudioGenerateComponents `json:"components,omitzero"`
}

// MossSoundeffectAudioGenerateInputs are the inputs of "moss_soundeffect/audio.generate"; nil takes the default.
type MossSoundeffectAudioGenerateInputs struct {
	CFGScale       *float64 `json:"cfgScale,omitempty"`
	Duration       *float64 `json:"duration,omitempty"`
	NegativePrompt *string  `json:"negativePrompt,omitempty"`
	Prompt         string   `json:"prompt"`
	Seed           *int64   `json:"seed,omitempty"`
	Shift          *float64 `json:"shift,omitempty"`
	Steps          *int     `json:"steps,omitempty"`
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

// MossTranscribeDiarizeAudioTranscribe is a request of "moss_transcribe_diarize/audio.transcribe".
type MossTranscribeDiarizeAudioTranscribe struct {
	Inputs     MossTranscribeDiarizeAudioTranscribeInputs     `json:"inputs"`
	Formats    TranscriptFormats                              `json:"formats,omitzero"`
	Components MossTranscribeDiarizeAudioTranscribeComponents `json:"components,omitzero"`
}

// MossTranscribeDiarizeAudioTranscribeInputs are the inputs of "moss_transcribe_diarize/audio.transcribe"; nil takes the default.
type MossTranscribeDiarizeAudioTranscribeInputs struct {
	Audios    []Media `json:"audios"`
	MaxTokens *int    `json:"maxTokens,omitempty"`
}

// MossTranscribeDiarizeAudioTranscribeComponents are the components of "moss_transcribe_diarize/audio.transcribe"; nil takes the default.
type MossTranscribeDiarizeAudioTranscribeComponents struct {
	Model *Component `json:"model,omitempty"`
}

// MossTranscribeDiarizeAudioTranscribeResult is the result of "moss_transcribe_diarize/audio.transcribe".
type MossTranscribeDiarizeAudioTranscribeResult struct {
	Transcript *Transcript
	// Request is the request as run, with defaults and the seed filled in.
	Request MossTranscribeDiarizeAudioTranscribe
}

func (MossTranscribeDiarizeAudioTranscribe) kind() string {
	return "moss_transcribe_diarize/audio.transcribe"
}

func (r MossTranscribeDiarizeAudioTranscribe) encode() (json.RawMessage, error) {
	return withKind(r.kind(), r)
}

func (MossTranscribeDiarizeAudioTranscribe) newResult(r *Result) (*MossTranscribeDiarizeAudioTranscribeResult, error) {
	result := &MossTranscribeDiarizeAudioTranscribeResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Transcript, _ = r.Outputs["transcript"].(*Transcript)
	return result, nil
}

// NafnetImageEnhance is a request of "nafnet/image.enhance".
type NafnetImageEnhance struct {
	Inputs     NafnetImageEnhanceInputs     `json:"inputs"`
	Formats    ImageFormats                 `json:"formats,omitzero"`
	Components NafnetImageEnhanceComponents `json:"components,omitzero"`
}

// NafnetImageEnhanceInputs are the inputs of "nafnet/image.enhance"; nil takes the default.
type NafnetImageEnhanceInputs struct {
	Images []Media `json:"images"`
}

// NafnetImageEnhanceComponents are the components of "nafnet/image.enhance"; nil takes the default.
type NafnetImageEnhanceComponents struct {
	Model *Component `json:"model,omitempty"`
}

// NafnetImageEnhanceResult is the result of "nafnet/image.enhance".
type NafnetImageEnhanceResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request NafnetImageEnhance
}

func (NafnetImageEnhance) kind() string { return "nafnet/image.enhance" }

func (r NafnetImageEnhance) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (NafnetImageEnhance) newResult(r *Result) (*NafnetImageEnhanceResult, error) {
	result := &NafnetImageEnhanceResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// NafnetDeblurImageEnhance is a request of "nafnet:deblur/image.enhance".
type NafnetDeblurImageEnhance struct {
	Inputs     NafnetDeblurImageEnhanceInputs     `json:"inputs"`
	Formats    ImageFormats                       `json:"formats,omitzero"`
	Components NafnetDeblurImageEnhanceComponents `json:"components,omitzero"`
}

// NafnetDeblurImageEnhanceInputs are the inputs of "nafnet:deblur/image.enhance"; nil takes the default.
type NafnetDeblurImageEnhanceInputs struct {
	Images []Media `json:"images"`
}

// NafnetDeblurImageEnhanceComponents are the components of "nafnet:deblur/image.enhance"; nil takes the default.
type NafnetDeblurImageEnhanceComponents struct {
	Model *Component `json:"model,omitempty"`
}

// NafnetDeblurImageEnhanceResult is the result of "nafnet:deblur/image.enhance".
type NafnetDeblurImageEnhanceResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request NafnetDeblurImageEnhance
}

func (NafnetDeblurImageEnhance) kind() string { return "nafnet:deblur/image.enhance" }

func (r NafnetDeblurImageEnhance) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (NafnetDeblurImageEnhance) newResult(r *Result) (*NafnetDeblurImageEnhanceResult, error) {
	result := &NafnetDeblurImageEnhanceResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// Qwen3AsrAudioTranscribe is a request of "qwen3_asr/audio.transcribe".
type Qwen3AsrAudioTranscribe struct {
	Inputs     Qwen3AsrAudioTranscribeInputs     `json:"inputs"`
	Formats    TranscriptFormats                 `json:"formats,omitzero"`
	Components Qwen3AsrAudioTranscribeComponents `json:"components,omitzero"`
}

// Qwen3AsrAudioTranscribeInputs are the inputs of "qwen3_asr/audio.transcribe"; nil takes the default.
type Qwen3AsrAudioTranscribeInputs struct {
	Audios     []Media `json:"audios"`
	Language   *string `json:"language,omitempty"`
	MaxTokens  *int    `json:"maxTokens,omitempty"`
	Timestamps *bool   `json:"timestamps,omitempty"`
}

// Qwen3AsrAudioTranscribeComponents are the components of "qwen3_asr/audio.transcribe"; nil takes the default.
type Qwen3AsrAudioTranscribeComponents struct {
	Aligner *Component `json:"aligner,omitempty"`
	Model   *Component `json:"model,omitempty"`
}

// Qwen3AsrAudioTranscribeResult is the result of "qwen3_asr/audio.transcribe".
type Qwen3AsrAudioTranscribeResult struct {
	Transcript *Transcript
	// Request is the request as run, with defaults and the seed filled in.
	Request Qwen3AsrAudioTranscribe
}

func (Qwen3AsrAudioTranscribe) kind() string { return "qwen3_asr/audio.transcribe" }

func (r Qwen3AsrAudioTranscribe) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Qwen3AsrAudioTranscribe) newResult(r *Result) (*Qwen3AsrAudioTranscribeResult, error) {
	result := &Qwen3AsrAudioTranscribeResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Transcript, _ = r.Outputs["transcript"].(*Transcript)
	return result, nil
}

// Qwen3TtsAudioSpeech is a request of "qwen3_tts/audio.speech".
type Qwen3TtsAudioSpeech struct {
	Inputs     Qwen3TtsAudioSpeechInputs     `json:"inputs"`
	Formats    AudioFormats                  `json:"formats,omitzero"`
	Components Qwen3TtsAudioSpeechComponents `json:"components,omitzero"`
}

// Qwen3TtsAudioSpeechInputs are the inputs of "qwen3_tts/audio.speech"; nil takes the default.
type Qwen3TtsAudioSpeechInputs struct {
	Language             *string          `json:"language,omitempty"`
	MaxTokens            *int             `json:"maxTokens,omitempty"`
	Prompt               string           `json:"prompt"`
	References           []VoiceReference `json:"references"`
	RepetitionPenalty    *float64         `json:"repetitionPenalty,omitempty"`
	Seed                 *int64           `json:"seed,omitempty"`
	SubtalkerTemperature *float64         `json:"subtalkerTemperature,omitempty"`
	SubtalkerTopK        *int             `json:"subtalkerTopK,omitempty"`
	SubtalkerTopP        *float64         `json:"subtalkerTopP,omitempty"`
	Temperature          *float64         `json:"temperature,omitempty"`
	TopK                 *int             `json:"topK,omitempty"`
	TopP                 *float64         `json:"topP,omitempty"`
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

// Qwen3TtsVoicedesignAudioSpeech is a request of "qwen3_tts:voicedesign/audio.speech".
type Qwen3TtsVoicedesignAudioSpeech struct {
	Inputs     Qwen3TtsVoicedesignAudioSpeechInputs     `json:"inputs"`
	Formats    AudioFormats                             `json:"formats,omitzero"`
	Components Qwen3TtsVoicedesignAudioSpeechComponents `json:"components,omitzero"`
}

// Qwen3TtsVoicedesignAudioSpeechInputs are the inputs of "qwen3_tts:voicedesign/audio.speech"; nil takes the default.
type Qwen3TtsVoicedesignAudioSpeechInputs struct {
	Instruct             string   `json:"instruct"`
	Language             *string  `json:"language,omitempty"`
	MaxTokens            *int     `json:"maxTokens,omitempty"`
	Prompt               string   `json:"prompt"`
	RepetitionPenalty    *float64 `json:"repetitionPenalty,omitempty"`
	Seed                 *int64   `json:"seed,omitempty"`
	SubtalkerTemperature *float64 `json:"subtalkerTemperature,omitempty"`
	SubtalkerTopK        *int     `json:"subtalkerTopK,omitempty"`
	SubtalkerTopP        *float64 `json:"subtalkerTopP,omitempty"`
	Temperature          *float64 `json:"temperature,omitempty"`
	TopK                 *int     `json:"topK,omitempty"`
	TopP                 *float64 `json:"topP,omitempty"`
}

// Qwen3TtsVoicedesignAudioSpeechComponents are the components of "qwen3_tts:voicedesign/audio.speech"; nil takes the default.
type Qwen3TtsVoicedesignAudioSpeechComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Qwen3TtsVoicedesignAudioSpeechResult is the result of "qwen3_tts:voicedesign/audio.speech".
type Qwen3TtsVoicedesignAudioSpeechResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request Qwen3TtsVoicedesignAudioSpeech
}

func (Qwen3TtsVoicedesignAudioSpeech) kind() string { return "qwen3_tts:voicedesign/audio.speech" }

func (r Qwen3TtsVoicedesignAudioSpeech) encode() (json.RawMessage, error) {
	return withKind(r.kind(), r)
}

func (Qwen3TtsVoicedesignAudioSpeech) newResult(r *Result) (*Qwen3TtsVoicedesignAudioSpeechResult, error) {
	result := &Qwen3TtsVoicedesignAudioSpeechResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// QwenImage21ImageEdit is a request of "qwen_image2_1/image.edit".
type QwenImage21ImageEdit struct {
	Inputs     QwenImage21ImageEditInputs     `json:"inputs"`
	Formats    ImageFormats                   `json:"formats,omitzero"`
	Components QwenImage21ImageEditComponents `json:"components,omitzero"`
}

// QwenImage21ImageEditInputs are the inputs of "qwen_image2_1/image.edit"; nil takes the default.
type QwenImage21ImageEditInputs struct {
	Alpha          *bool    `json:"alpha,omitempty"`
	CFGScale       *float64 `json:"cfgScale,omitempty"`
	Eta            *float64 `json:"eta,omitempty"`
	Height         int      `json:"height"`
	Images         []Media  `json:"images"`
	NegativePrompt *string  `json:"negativePrompt,omitempty"`
	Prompt         string   `json:"prompt"`
	Sampler        *string  `json:"sampler,omitempty"`
	Scheduler      *string  `json:"scheduler,omitempty"`
	Seed           *int64   `json:"seed,omitempty"`
	Shift          *float64 `json:"shift,omitempty"`
	Steps          *int     `json:"steps,omitempty"`
	Width          int      `json:"width"`
}

// QwenImage21ImageEditComponents are the components of "qwen_image2_1/image.edit"; nil takes the default.
type QwenImage21ImageEditComponents struct {
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *Component          `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// QwenImage21ImageEditResult is the result of "qwen_image2_1/image.edit".
type QwenImage21ImageEditResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request QwenImage21ImageEdit
}

func (QwenImage21ImageEdit) kind() string { return "qwen_image2_1/image.edit" }

func (r QwenImage21ImageEdit) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (QwenImage21ImageEdit) newResult(r *Result) (*QwenImage21ImageEditResult, error) {
	result := &QwenImage21ImageEditResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// QwenImage21ImageGenerate is a request of "qwen_image2_1/image.generate".
type QwenImage21ImageGenerate struct {
	Inputs     QwenImage21ImageGenerateInputs     `json:"inputs"`
	Formats    ImageFormats                       `json:"formats,omitzero"`
	Components QwenImage21ImageGenerateComponents `json:"components,omitzero"`
}

// QwenImage21ImageGenerateInputs are the inputs of "qwen_image2_1/image.generate"; nil takes the default.
type QwenImage21ImageGenerateInputs struct {
	Alpha          *bool    `json:"alpha,omitempty"`
	CFGScale       *float64 `json:"cfgScale,omitempty"`
	Eta            *float64 `json:"eta,omitempty"`
	Height         int      `json:"height"`
	NegativePrompt *string  `json:"negativePrompt,omitempty"`
	Prompt         string   `json:"prompt"`
	Sampler        *string  `json:"sampler,omitempty"`
	Scheduler      *string  `json:"scheduler,omitempty"`
	Seed           *int64   `json:"seed,omitempty"`
	Shift          *float64 `json:"shift,omitempty"`
	Steps          *int     `json:"steps,omitempty"`
	Width          int      `json:"width"`
}

// QwenImage21ImageGenerateComponents are the components of "qwen_image2_1/image.generate"; nil takes the default.
type QwenImage21ImageGenerateComponents struct {
	DiffusionModel *ComponentWithLoras `json:"diffusionModel,omitempty"`
	LLM            *Component          `json:"llm,omitempty"`
	VAE            *Component          `json:"vae,omitempty"`
}

// QwenImage21ImageGenerateResult is the result of "qwen_image2_1/image.generate".
type QwenImage21ImageGenerateResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request QwenImage21ImageGenerate
}

func (QwenImage21ImageGenerate) kind() string { return "qwen_image2_1/image.generate" }

func (r QwenImage21ImageGenerate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (QwenImage21ImageGenerate) newResult(r *Result) (*QwenImage21ImageGenerateResult, error) {
	result := &QwenImage21ImageGenerateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// RealCuganImageUpscale is a request of "real_cugan/image.upscale".
type RealCuganImageUpscale struct {
	Inputs     RealCuganImageUpscaleInputs     `json:"inputs"`
	Formats    ImageFormats                    `json:"formats,omitzero"`
	Components RealCuganImageUpscaleComponents `json:"components,omitzero"`
}

// RealCuganImageUpscaleInputs are the inputs of "real_cugan/image.upscale"; nil takes the default.
type RealCuganImageUpscaleInputs struct {
	Images []Media `json:"images"`
}

// RealCuganImageUpscaleComponents are the components of "real_cugan/image.upscale"; nil takes the default.
type RealCuganImageUpscaleComponents struct {
	Model *Component `json:"model,omitempty"`
}

// RealCuganImageUpscaleResult is the result of "real_cugan/image.upscale".
type RealCuganImageUpscaleResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request RealCuganImageUpscale
}

func (RealCuganImageUpscale) kind() string { return "real_cugan/image.upscale" }

func (r RealCuganImageUpscale) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (RealCuganImageUpscale) newResult(r *Result) (*RealCuganImageUpscaleResult, error) {
	result := &RealCuganImageUpscaleResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// RealesrganImageUpscale is a request of "realesrgan/image.upscale".
type RealesrganImageUpscale struct {
	Inputs     RealesrganImageUpscaleInputs     `json:"inputs"`
	Formats    ImageFormats                     `json:"formats,omitzero"`
	Components RealesrganImageUpscaleComponents `json:"components,omitzero"`
}

// RealesrganImageUpscaleInputs are the inputs of "realesrgan/image.upscale"; nil takes the default.
type RealesrganImageUpscaleInputs struct {
	Images []Media `json:"images"`
}

// RealesrganImageUpscaleComponents are the components of "realesrgan/image.upscale"; nil takes the default.
type RealesrganImageUpscaleComponents struct {
	Model *Component `json:"model,omitempty"`
}

// RealesrganImageUpscaleResult is the result of "realesrgan/image.upscale".
type RealesrganImageUpscaleResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request RealesrganImageUpscale
}

func (RealesrganImageUpscale) kind() string { return "realesrgan/image.upscale" }

func (r RealesrganImageUpscale) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (RealesrganImageUpscale) newResult(r *Result) (*RealesrganImageUpscaleResult, error) {
	result := &RealesrganImageUpscaleResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// RealesrganAnimevideov3ImageUpscale is a request of "realesrgan:animevideov3/image.upscale".
type RealesrganAnimevideov3ImageUpscale struct {
	Inputs     RealesrganAnimevideov3ImageUpscaleInputs     `json:"inputs"`
	Formats    ImageFormats                                 `json:"formats,omitzero"`
	Components RealesrganAnimevideov3ImageUpscaleComponents `json:"components,omitzero"`
}

// RealesrganAnimevideov3ImageUpscaleInputs are the inputs of "realesrgan:animevideov3/image.upscale"; nil takes the default.
type RealesrganAnimevideov3ImageUpscaleInputs struct {
	Images []Media `json:"images"`
}

// RealesrganAnimevideov3ImageUpscaleComponents are the components of "realesrgan:animevideov3/image.upscale"; nil takes the default.
type RealesrganAnimevideov3ImageUpscaleComponents struct {
	Model *Component `json:"model,omitempty"`
}

// RealesrganAnimevideov3ImageUpscaleResult is the result of "realesrgan:animevideov3/image.upscale".
type RealesrganAnimevideov3ImageUpscaleResult struct {
	Image *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request RealesrganAnimevideov3ImageUpscale
}

func (RealesrganAnimevideov3ImageUpscale) kind() string {
	return "realesrgan:animevideov3/image.upscale"
}

func (r RealesrganAnimevideov3ImageUpscale) encode() (json.RawMessage, error) {
	return withKind(r.kind(), r)
}

func (RealesrganAnimevideov3ImageUpscale) newResult(r *Result) (*RealesrganAnimevideov3ImageUpscaleResult, error) {
	result := &RealesrganAnimevideov3ImageUpscaleResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	return result, nil
}

// RelayVsrVideoUpscale is a request of "relay_vsr/video.upscale".
type RelayVsrVideoUpscale struct {
	Inputs     RelayVsrVideoUpscaleInputs     `json:"inputs"`
	Formats    VideoFormats                   `json:"formats,omitzero"`
	Components RelayVsrVideoUpscaleComponents `json:"components,omitzero"`
}

// RelayVsrVideoUpscaleInputs are the inputs of "relay_vsr/video.upscale"; nil takes the default.
type RelayVsrVideoUpscaleInputs struct {
	Scale      *int         `json:"scale,omitempty"`
	Seed       *int64       `json:"seed,omitempty"`
	Videos     []VideoInput `json:"videos"`
	WindowSize *int         `json:"windowSize,omitempty"`
}

// RelayVsrVideoUpscaleComponents are the components of "relay_vsr/video.upscale"; nil takes the default.
type RelayVsrVideoUpscaleComponents struct {
	DiffusionModel *Component `json:"diffusionModel,omitempty"`
	VAE            *Component `json:"vae,omitempty"`
}

// RelayVsrVideoUpscaleResult is the result of "relay_vsr/video.upscale". Only the outputs of its formats are set.
type RelayVsrVideoUpscaleResult struct {
	// Audio is set with Formats.Audio.
	Audio *Audio
	// Frames is set with Formats.Frames, or Formats.Images.
	Frames *Images
	// Image is set with Formats.Image and Formats.Frame.
	Image *Image
	// Video is set with Formats.Video, the default, or Formats.Frames.
	Video *Video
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
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// RfDetrImageDetect is a request of "rf_detr/image.detect".
type RfDetrImageDetect struct {
	Inputs     RfDetrImageDetectInputs     `json:"inputs"`
	Formats    DetectionsFormats           `json:"formats,omitzero"`
	Components RfDetrImageDetectComponents `json:"components,omitzero"`
}

// RfDetrImageDetectInputs are the inputs of "rf_detr/image.detect"; nil takes the default.
type RfDetrImageDetectInputs struct {
	Images         []Media  `json:"images"`
	ScoreThreshold *float64 `json:"scoreThreshold,omitempty"`
}

// RfDetrImageDetectComponents are the components of "rf_detr/image.detect"; nil takes the default.
type RfDetrImageDetectComponents struct {
	Model *Component `json:"model,omitempty"`
}

// RfDetrImageDetectResult is the result of "rf_detr/image.detect".
type RfDetrImageDetectResult struct {
	Detections *Detections
	// Request is the request as run, with defaults and the seed filled in.
	Request RfDetrImageDetect
}

func (RfDetrImageDetect) kind() string { return "rf_detr/image.detect" }

func (r RfDetrImageDetect) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (RfDetrImageDetect) newResult(r *Result) (*RfDetrImageDetectResult, error) {
	result := &RfDetrImageDetectResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Detections, _ = r.Outputs["detections"].(*Detections)
	return result, nil
}

// RfDetrVideoTrack is a request of "rf_detr/video.track".
type RfDetrVideoTrack struct {
	Inputs     RfDetrVideoTrackInputs     `json:"inputs"`
	Formats    TracksFormats              `json:"formats,omitzero"`
	Components RfDetrVideoTrackComponents `json:"components,omitzero"`
}

// RfDetrVideoTrackInputs are the inputs of "rf_detr/video.track"; nil takes the default.
type RfDetrVideoTrackInputs struct {
	Cuts           []int        `json:"cuts,omitempty"`
	MaxLostFrames  *int         `json:"maxLostFrames,omitempty"`
	ScoreThreshold *float64     `json:"scoreThreshold,omitempty"`
	Videos         []VideoInput `json:"videos"`
}

// RfDetrVideoTrackComponents are the components of "rf_detr/video.track"; nil takes the default.
type RfDetrVideoTrackComponents struct {
	Model *Component `json:"model,omitempty"`
}

// RfDetrVideoTrackResult is the result of "rf_detr/video.track".
type RfDetrVideoTrackResult struct {
	Tracks *Tracks
	// Request is the request as run, with defaults and the seed filled in.
	Request RfDetrVideoTrack
}

func (RfDetrVideoTrack) kind() string { return "rf_detr/video.track" }

func (r RfDetrVideoTrack) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (RfDetrVideoTrack) newResult(r *Result) (*RfDetrVideoTrackResult, error) {
	result := &RfDetrVideoTrackResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Tracks, _ = r.Outputs["tracks"].(*Tracks)
	return result, nil
}

// RifeVideoInterpolate is a request of "rife/video.interpolate".
type RifeVideoInterpolate struct {
	Inputs     RifeVideoInterpolateInputs     `json:"inputs"`
	Formats    VideoFormats                   `json:"formats,omitzero"`
	Components RifeVideoInterpolateComponents `json:"components,omitzero"`
}

// RifeVideoInterpolateInputs are the inputs of "rife/video.interpolate"; nil takes the default.
type RifeVideoInterpolateInputs struct {
	Cuts   []int        `json:"cuts,omitempty"`
	Videos []VideoInput `json:"videos"`
}

// RifeVideoInterpolateComponents are the components of "rife/video.interpolate"; nil takes the default.
type RifeVideoInterpolateComponents struct {
	Model *Component `json:"model,omitempty"`
}

// RifeVideoInterpolateResult is the result of "rife/video.interpolate". Only the outputs of its formats are set.
type RifeVideoInterpolateResult struct {
	// Audio is set with Formats.Audio.
	Audio *Audio
	// Frames is set with Formats.Frames, or Formats.Images.
	Frames *Images
	// Image is set with Formats.Image and Formats.Frame.
	Image *Image
	// Video is set with Formats.Video, the default, or Formats.Frames.
	Video *Video
	// Request is the request as run, with defaults and the seed filled in.
	Request RifeVideoInterpolate
}

func (RifeVideoInterpolate) kind() string { return "rife/video.interpolate" }

func (r RifeVideoInterpolate) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (RifeVideoInterpolate) newResult(r *Result) (*RifeVideoInterpolateResult, error) {
	result := &RifeVideoInterpolateResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	result.Frames, _ = r.Outputs["frames"].(*Images)
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// RtmwImagePose is a request of "rtmw/image.pose".
type RtmwImagePose struct {
	Inputs     RtmwImagePoseInputs     `json:"inputs"`
	Formats    PosesFormats            `json:"formats,omitzero"`
	Components RtmwImagePoseComponents `json:"components,omitzero"`
}

// RtmwImagePoseInputs are the inputs of "rtmw/image.pose"; nil takes the default.
type RtmwImagePoseInputs struct {
	Boxes          []Box    `json:"boxes,omitempty"`
	DrawBody       *bool    `json:"drawBody,omitempty"`
	DrawFace       *bool    `json:"drawFace,omitempty"`
	DrawHands      *bool    `json:"drawHands,omitempty"`
	Images         []Media  `json:"images"`
	ScoreThreshold *float64 `json:"scoreThreshold,omitempty"`
}

// RtmwImagePoseComponents are the components of "rtmw/image.pose"; nil takes the default.
type RtmwImagePoseComponents struct {
	Model *Component `json:"model,omitempty"`
}

// RtmwImagePoseResult is the result of "rtmw/image.pose".
type RtmwImagePoseResult struct {
	Image *Image
	Poses *Poses
	// Request is the request as run, with defaults and the seed filled in.
	Request RtmwImagePose
}

func (RtmwImagePose) kind() string { return "rtmw/image.pose" }

func (r RtmwImagePose) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (RtmwImagePose) newResult(r *Result) (*RtmwImagePoseResult, error) {
	result := &RtmwImagePoseResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Poses, _ = r.Outputs["poses"].(*Poses)
	return result, nil
}

// SamImageSegment is a request of "sam/image.segment".
type SamImageSegment struct {
	Inputs     SamImageSegmentInputs     `json:"inputs"`
	Formats    ImageFormats              `json:"formats,omitzero"`
	Components SamImageSegmentComponents `json:"components,omitzero"`
}

// SamImageSegmentInputs are the inputs of "sam/image.segment"; nil takes the default.
type SamImageSegmentInputs struct {
	Box    *Box    `json:"box,omitempty"`
	Images []Media `json:"images"`
	Points []Point `json:"points,omitempty"`
}

// SamImageSegmentComponents are the components of "sam/image.segment"; nil takes the default.
type SamImageSegmentComponents struct {
	Model *Component `json:"model,omitempty"`
}

// SamImageSegmentResult is the result of "sam/image.segment".
type SamImageSegmentResult struct {
	Mask *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request SamImageSegment
}

func (SamImageSegment) kind() string { return "sam/image.segment" }

func (r SamImageSegment) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (SamImageSegment) newResult(r *Result) (*SamImageSegmentResult, error) {
	result := &SamImageSegmentResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Mask, _ = r.Outputs["mask"].(*Image)
	return result, nil
}

// Sam21ImageSegment is a request of "sam2_1/image.segment".
type Sam21ImageSegment struct {
	Inputs     Sam21ImageSegmentInputs     `json:"inputs"`
	Formats    ImageFormats                `json:"formats,omitzero"`
	Components Sam21ImageSegmentComponents `json:"components,omitzero"`
}

// Sam21ImageSegmentInputs are the inputs of "sam2_1/image.segment"; nil takes the default.
type Sam21ImageSegmentInputs struct {
	Box    *Box    `json:"box,omitempty"`
	Images []Media `json:"images"`
	Points []Point `json:"points,omitempty"`
}

// Sam21ImageSegmentComponents are the components of "sam2_1/image.segment"; nil takes the default.
type Sam21ImageSegmentComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Sam21ImageSegmentResult is the result of "sam2_1/image.segment".
type Sam21ImageSegmentResult struct {
	Mask *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request Sam21ImageSegment
}

func (Sam21ImageSegment) kind() string { return "sam2_1/image.segment" }

func (r Sam21ImageSegment) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Sam21ImageSegment) newResult(r *Result) (*Sam21ImageSegmentResult, error) {
	result := &Sam21ImageSegmentResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Mask, _ = r.Outputs["mask"].(*Image)
	return result, nil
}

// Sam21VideoSegment is a request of "sam2_1/video.segment".
type Sam21VideoSegment struct {
	Inputs     Sam21VideoSegmentInputs     `json:"inputs"`
	Formats    VideoFormats                `json:"formats,omitzero"`
	Components Sam21VideoSegmentComponents `json:"components,omitzero"`
}

// Sam21VideoSegmentInputs are the inputs of "sam2_1/video.segment"; nil takes the default.
type Sam21VideoSegmentInputs struct {
	Box    *Box         `json:"box,omitempty"`
	Points []Point      `json:"points,omitempty"`
	Videos []VideoInput `json:"videos"`
}

// Sam21VideoSegmentComponents are the components of "sam2_1/video.segment"; nil takes the default.
type Sam21VideoSegmentComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Sam21VideoSegmentResult is the result of "sam2_1/video.segment". Only the outputs of its formats are set.
type Sam21VideoSegmentResult struct {
	// Frames is set with Formats.Frames, or Formats.Images.
	Frames *Images
	// Image is set with Formats.Image and Formats.Frame.
	Image *Image
	// Video is set with Formats.Video, the default, or Formats.Frames.
	Video *Video
	// Request is the request as run, with defaults and the seed filled in.
	Request Sam21VideoSegment
}

func (Sam21VideoSegment) kind() string { return "sam2_1/video.segment" }

func (r Sam21VideoSegment) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Sam21VideoSegment) newResult(r *Result) (*Sam21VideoSegmentResult, error) {
	result := &Sam21VideoSegmentResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Frames, _ = r.Outputs["frames"].(*Images)
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// Sam3ImageSegment is a request of "sam3/image.segment".
type Sam3ImageSegment struct {
	Inputs     Sam3ImageSegmentInputs     `json:"inputs"`
	Formats    DetectionsFormats          `json:"formats,omitzero"`
	Components Sam3ImageSegmentComponents `json:"components,omitzero"`
}

// Sam3ImageSegmentInputs are the inputs of "sam3/image.segment"; nil takes the default.
type Sam3ImageSegmentInputs struct {
	Images         []Media  `json:"images"`
	Prompt         string   `json:"prompt"`
	ScoreThreshold *float64 `json:"scoreThreshold,omitempty"`
}

// Sam3ImageSegmentComponents are the components of "sam3/image.segment"; nil takes the default.
type Sam3ImageSegmentComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Sam3ImageSegmentResult is the result of "sam3/image.segment".
type Sam3ImageSegmentResult struct {
	Detections *Detections
	Masks      *Images
	// Request is the request as run, with defaults and the seed filled in.
	Request Sam3ImageSegment
}

func (Sam3ImageSegment) kind() string { return "sam3/image.segment" }

func (r Sam3ImageSegment) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Sam3ImageSegment) newResult(r *Result) (*Sam3ImageSegmentResult, error) {
	result := &Sam3ImageSegmentResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Detections, _ = r.Outputs["detections"].(*Detections)
	result.Masks, _ = r.Outputs["masks"].(*Images)
	return result, nil
}

// Sam31ImageSegment is a request of "sam3_1/image.segment".
type Sam31ImageSegment struct {
	Inputs     Sam31ImageSegmentInputs     `json:"inputs"`
	Formats    DetectionsFormats           `json:"formats,omitzero"`
	Components Sam31ImageSegmentComponents `json:"components,omitzero"`
}

// Sam31ImageSegmentInputs are the inputs of "sam3_1/image.segment"; nil takes the default.
type Sam31ImageSegmentInputs struct {
	Images         []Media  `json:"images"`
	Prompt         string   `json:"prompt"`
	ScoreThreshold *float64 `json:"scoreThreshold,omitempty"`
}

// Sam31ImageSegmentComponents are the components of "sam3_1/image.segment"; nil takes the default.
type Sam31ImageSegmentComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Sam31ImageSegmentResult is the result of "sam3_1/image.segment".
type Sam31ImageSegmentResult struct {
	Detections *Detections
	Masks      *Images
	// Request is the request as run, with defaults and the seed filled in.
	Request Sam31ImageSegment
}

func (Sam31ImageSegment) kind() string { return "sam3_1/image.segment" }

func (r Sam31ImageSegment) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Sam31ImageSegment) newResult(r *Result) (*Sam31ImageSegmentResult, error) {
	result := &Sam31ImageSegmentResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Detections, _ = r.Outputs["detections"].(*Detections)
	result.Masks, _ = r.Outputs["masks"].(*Images)
	return result, nil
}

// Sam31VideoSegment is a request of "sam3_1/video.segment".
type Sam31VideoSegment struct {
	Inputs     Sam31VideoSegmentInputs     `json:"inputs"`
	Formats    VideoFormats                `json:"formats,omitzero"`
	Components Sam31VideoSegmentComponents `json:"components,omitzero"`
}

// Sam31VideoSegmentInputs are the inputs of "sam3_1/video.segment"; nil takes the default.
type Sam31VideoSegmentInputs struct {
	MemoryHistory  *int         `json:"memoryHistory,omitempty"`
	PointerHistory *int         `json:"pointerHistory,omitempty"`
	Prompt         string       `json:"prompt"`
	ScoreThreshold *float64     `json:"scoreThreshold,omitempty"`
	Videos         []VideoInput `json:"videos"`
}

// Sam31VideoSegmentComponents are the components of "sam3_1/video.segment"; nil takes the default.
type Sam31VideoSegmentComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Sam31VideoSegmentResult is the result of "sam3_1/video.segment". Only the outputs of its formats are set.
type Sam31VideoSegmentResult struct {
	// Frames is set with Formats.Frames, or Formats.Images.
	Frames *Images
	// Image is set with Formats.Image and Formats.Frame.
	Image  *Image
	Tracks *Tracks
	// Video is set with Formats.Video, the default, or Formats.Frames.
	Video *Video
	// Request is the request as run, with defaults and the seed filled in.
	Request Sam31VideoSegment
}

func (Sam31VideoSegment) kind() string { return "sam3_1/video.segment" }

func (r Sam31VideoSegment) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Sam31VideoSegment) newResult(r *Result) (*Sam31VideoSegmentResult, error) {
	result := &Sam31VideoSegmentResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Frames, _ = r.Outputs["frames"].(*Images)
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Tracks, _ = r.Outputs["tracks"].(*Tracks)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// Seedvr2VideoUpscale is a request of "seedvr2/video.upscale".
type Seedvr2VideoUpscale struct {
	Inputs     Seedvr2VideoUpscaleInputs     `json:"inputs"`
	Formats    VideoFormats                  `json:"formats,omitzero"`
	Components Seedvr2VideoUpscaleComponents `json:"components,omitzero"`
}

// Seedvr2VideoUpscaleInputs are the inputs of "seedvr2/video.upscale"; nil takes the default.
type Seedvr2VideoUpscaleInputs struct {
	Resolution        *int         `json:"resolution,omitempty"`
	Seed              *int64       `json:"seed,omitempty"`
	TemporalChunkSize *int         `json:"temporalChunkSize,omitempty"`
	Videos            []VideoInput `json:"videos"`
}

// Seedvr2VideoUpscaleComponents are the components of "seedvr2/video.upscale"; nil takes the default.
type Seedvr2VideoUpscaleComponents struct {
	DiffusionModel *Component `json:"diffusionModel,omitempty"`
	VAE            *Component `json:"vae,omitempty"`
}

// Seedvr2VideoUpscaleResult is the result of "seedvr2/video.upscale". Only the outputs of its formats are set.
type Seedvr2VideoUpscaleResult struct {
	// Audio is set with Formats.Audio.
	Audio *Audio
	// Frames is set with Formats.Frames, or Formats.Images.
	Frames *Images
	// Image is set with Formats.Image and Formats.Frame.
	Image *Image
	// Video is set with Formats.Video, the default, or Formats.Frames.
	Video *Video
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
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// SidonAudioEnhance is a request of "sidon/audio.enhance".
type SidonAudioEnhance struct {
	Inputs     SidonAudioEnhanceInputs     `json:"inputs"`
	Formats    AudioFormats                `json:"formats,omitzero"`
	Components SidonAudioEnhanceComponents `json:"components,omitzero"`
}

// SidonAudioEnhanceInputs are the inputs of "sidon/audio.enhance"; nil takes the default.
type SidonAudioEnhanceInputs struct {
	Audios []Media `json:"audios"`
}

// SidonAudioEnhanceComponents are the components of "sidon/audio.enhance"; nil takes the default.
type SidonAudioEnhanceComponents struct {
	Model *Component `json:"model,omitempty"`
}

// SidonAudioEnhanceResult is the result of "sidon/audio.enhance".
type SidonAudioEnhanceResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request SidonAudioEnhance
}

func (SidonAudioEnhance) kind() string { return "sidon/audio.enhance" }

func (r SidonAudioEnhance) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (SidonAudioEnhance) newResult(r *Result) (*SidonAudioEnhanceResult, error) {
	result := &SidonAudioEnhanceResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// Siglip2ImageEmbed is a request of "siglip2/image.embed".
type Siglip2ImageEmbed struct {
	Inputs     Siglip2ImageEmbedInputs     `json:"inputs"`
	Formats    EmbeddingFormats            `json:"formats,omitzero"`
	Components Siglip2ImageEmbedComponents `json:"components,omitzero"`
}

// Siglip2ImageEmbedInputs are the inputs of "siglip2/image.embed"; nil takes the default.
type Siglip2ImageEmbedInputs struct {
	Images []Media `json:"images"`
}

// Siglip2ImageEmbedComponents are the components of "siglip2/image.embed"; nil takes the default.
type Siglip2ImageEmbedComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Siglip2ImageEmbedResult is the result of "siglip2/image.embed".
type Siglip2ImageEmbedResult struct {
	Embedding *Embedding
	// Request is the request as run, with defaults and the seed filled in.
	Request Siglip2ImageEmbed
}

func (Siglip2ImageEmbed) kind() string { return "siglip2/image.embed" }

func (r Siglip2ImageEmbed) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Siglip2ImageEmbed) newResult(r *Result) (*Siglip2ImageEmbedResult, error) {
	result := &Siglip2ImageEmbedResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Embedding, _ = r.Outputs["embedding"].(*Embedding)
	return result, nil
}

// Siglip2TextEmbed is a request of "siglip2/text.embed".
type Siglip2TextEmbed struct {
	Inputs     Siglip2TextEmbedInputs     `json:"inputs"`
	Formats    EmbeddingFormats           `json:"formats,omitzero"`
	Components Siglip2TextEmbedComponents `json:"components,omitzero"`
}

// Siglip2TextEmbedInputs are the inputs of "siglip2/text.embed"; nil takes the default.
type Siglip2TextEmbedInputs struct {
	Prompt string `json:"prompt"`
}

// Siglip2TextEmbedComponents are the components of "siglip2/text.embed"; nil takes the default.
type Siglip2TextEmbedComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Siglip2TextEmbedResult is the result of "siglip2/text.embed".
type Siglip2TextEmbedResult struct {
	Embedding *Embedding
	// Request is the request as run, with defaults and the seed filled in.
	Request Siglip2TextEmbed
}

func (Siglip2TextEmbed) kind() string { return "siglip2/text.embed" }

func (r Siglip2TextEmbed) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Siglip2TextEmbed) newResult(r *Result) (*Siglip2TextEmbedResult, error) {
	result := &Siglip2TextEmbedResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Embedding, _ = r.Outputs["embedding"].(*Embedding)
	return result, nil
}

// StableAudioAudioGenerate is a request of "stable_audio/audio.generate".
type StableAudioAudioGenerate struct {
	Inputs     StableAudioAudioGenerateInputs     `json:"inputs"`
	Formats    AudioFormats                       `json:"formats,omitzero"`
	Components StableAudioAudioGenerateComponents `json:"components,omitzero"`
}

// StableAudioAudioGenerateInputs are the inputs of "stable_audio/audio.generate"; nil takes the default.
type StableAudioAudioGenerateInputs struct {
	ApgScale       *float64 `json:"apgScale,omitempty"`
	CFGScale       *float64 `json:"cfgScale,omitempty"`
	Duration       *float64 `json:"duration,omitempty"`
	NegativePrompt *string  `json:"negativePrompt,omitempty"`
	Prompt         string   `json:"prompt"`
	Sampler        *string  `json:"sampler,omitempty"`
	Seed           *int64   `json:"seed,omitempty"`
	Steps          *int     `json:"steps,omitempty"`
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

// Transnet2VideoShots is a request of "transnet2/video.shots".
type Transnet2VideoShots struct {
	Inputs     Transnet2VideoShotsInputs     `json:"inputs"`
	Formats    ShotsFormats                  `json:"formats,omitzero"`
	Components Transnet2VideoShotsComponents `json:"components,omitzero"`
}

// Transnet2VideoShotsInputs are the inputs of "transnet2/video.shots"; nil takes the default.
type Transnet2VideoShotsInputs struct {
	ScoreThreshold *float64     `json:"scoreThreshold,omitempty"`
	Videos         []VideoInput `json:"videos"`
}

// Transnet2VideoShotsComponents are the components of "transnet2/video.shots"; nil takes the default.
type Transnet2VideoShotsComponents struct {
	Model *Component `json:"model,omitempty"`
}

// Transnet2VideoShotsResult is the result of "transnet2/video.shots".
type Transnet2VideoShotsResult struct {
	Shots *Shots
	// Request is the request as run, with defaults and the seed filled in.
	Request Transnet2VideoShots
}

func (Transnet2VideoShots) kind() string { return "transnet2/video.shots" }

func (r Transnet2VideoShots) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (Transnet2VideoShots) newResult(r *Result) (*Transnet2VideoShotsResult, error) {
	result := &Transnet2VideoShotsResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Shots, _ = r.Outputs["shots"].(*Shots)
	return result, nil
}

// VideoDepthAnythingVideoGeometry is a request of "video_depth_anything/video.geometry".
type VideoDepthAnythingVideoGeometry struct {
	Inputs     VideoDepthAnythingVideoGeometryInputs     `json:"inputs"`
	Formats    VideoFormats                              `json:"formats,omitzero"`
	Components VideoDepthAnythingVideoGeometryComponents `json:"components,omitzero"`
}

// VideoDepthAnythingVideoGeometryInputs are the inputs of "video_depth_anything/video.geometry"; nil takes the default.
type VideoDepthAnythingVideoGeometryInputs struct {
	InputSize *int         `json:"inputSize,omitempty"`
	Videos    []VideoInput `json:"videos"`
}

// VideoDepthAnythingVideoGeometryComponents are the components of "video_depth_anything/video.geometry"; nil takes the default.
type VideoDepthAnythingVideoGeometryComponents struct {
	Model *Component `json:"model,omitempty"`
}

// VideoDepthAnythingVideoGeometryResult is the result of "video_depth_anything/video.geometry". Only the outputs of its formats are set.
type VideoDepthAnythingVideoGeometryResult struct {
	// Depth is set with Formats.Raster.
	Depth *Raster
	// Frames is set with Formats.Frames, or Formats.Images.
	Frames *Images
	// Image is set with Formats.Image and Formats.Frame.
	Image *Image
	// Video is set with Formats.Video, the default, or Formats.Frames.
	Video *Video
	// Request is the request as run, with defaults and the seed filled in.
	Request VideoDepthAnythingVideoGeometry
}

func (VideoDepthAnythingVideoGeometry) kind() string { return "video_depth_anything/video.geometry" }

func (r VideoDepthAnythingVideoGeometry) encode() (json.RawMessage, error) {
	return withKind(r.kind(), r)
}

func (VideoDepthAnythingVideoGeometry) newResult(r *Result) (*VideoDepthAnythingVideoGeometryResult, error) {
	result := &VideoDepthAnythingVideoGeometryResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Depth, _ = r.Outputs["depth"].(*Raster)
	result.Frames, _ = r.Outputs["frames"].(*Images)
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// VideoDepthAnythingMetricVideoGeometry is a request of "video_depth_anything:metric/video.geometry".
type VideoDepthAnythingMetricVideoGeometry struct {
	Inputs     VideoDepthAnythingMetricVideoGeometryInputs     `json:"inputs"`
	Formats    VideoFormats                                    `json:"formats,omitzero"`
	Components VideoDepthAnythingMetricVideoGeometryComponents `json:"components,omitzero"`
}

// VideoDepthAnythingMetricVideoGeometryInputs are the inputs of "video_depth_anything:metric/video.geometry"; nil takes the default.
type VideoDepthAnythingMetricVideoGeometryInputs struct {
	InputSize *int         `json:"inputSize,omitempty"`
	Videos    []VideoInput `json:"videos"`
}

// VideoDepthAnythingMetricVideoGeometryComponents are the components of "video_depth_anything:metric/video.geometry"; nil takes the default.
type VideoDepthAnythingMetricVideoGeometryComponents struct {
	Model *Component `json:"model,omitempty"`
}

// VideoDepthAnythingMetricVideoGeometryResult is the result of "video_depth_anything:metric/video.geometry". Only the outputs of its formats are set.
type VideoDepthAnythingMetricVideoGeometryResult struct {
	// Depth is set with Formats.Raster.
	Depth *Raster
	// Frames is set with Formats.Frames, or Formats.Images.
	Frames *Images
	// Image is set with Formats.Image and Formats.Frame.
	Image *Image
	// Video is set with Formats.Video, the default, or Formats.Frames.
	Video *Video
	// Request is the request as run, with defaults and the seed filled in.
	Request VideoDepthAnythingMetricVideoGeometry
}

func (VideoDepthAnythingMetricVideoGeometry) kind() string {
	return "video_depth_anything:metric/video.geometry"
}

func (r VideoDepthAnythingMetricVideoGeometry) encode() (json.RawMessage, error) {
	return withKind(r.kind(), r)
}

func (VideoDepthAnythingMetricVideoGeometry) newResult(r *Result) (*VideoDepthAnythingMetricVideoGeometryResult, error) {
	result := &VideoDepthAnythingMetricVideoGeometryResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Depth, _ = r.Outputs["depth"].(*Raster)
	result.Frames, _ = r.Outputs["frames"].(*Images)
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Video, _ = r.Outputs["video"].(*Video)
	return result, nil
}

// VideomaeVideoClassify is a request of "videomae/video.classify".
type VideomaeVideoClassify struct {
	Inputs     VideomaeVideoClassifyInputs     `json:"inputs"`
	Formats    ClassesFormats                  `json:"formats,omitzero"`
	Components VideomaeVideoClassifyComponents `json:"components,omitzero"`
}

// VideomaeVideoClassifyInputs are the inputs of "videomae/video.classify"; nil takes the default.
type VideomaeVideoClassifyInputs struct {
	Videos []VideoInput `json:"videos"`
}

// VideomaeVideoClassifyComponents are the components of "videomae/video.classify"; nil takes the default.
type VideomaeVideoClassifyComponents struct {
	Model *Component `json:"model,omitempty"`
}

// VideomaeVideoClassifyResult is the result of "videomae/video.classify".
type VideomaeVideoClassifyResult struct {
	Classes *Classes
	// Request is the request as run, with defaults and the seed filled in.
	Request VideomaeVideoClassify
}

func (VideomaeVideoClassify) kind() string { return "videomae/video.classify" }

func (r VideomaeVideoClassify) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (VideomaeVideoClassify) newResult(r *Result) (*VideomaeVideoClassifyResult, error) {
	result := &VideomaeVideoClassifyResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Classes, _ = r.Outputs["classes"].(*Classes)
	return result, nil
}

// VideoprismTextEmbed is a request of "videoprism/text.embed".
type VideoprismTextEmbed struct {
	Inputs     VideoprismTextEmbedInputs     `json:"inputs"`
	Formats    EmbeddingFormats              `json:"formats,omitzero"`
	Components VideoprismTextEmbedComponents `json:"components,omitzero"`
}

// VideoprismTextEmbedInputs are the inputs of "videoprism/text.embed"; nil takes the default.
type VideoprismTextEmbedInputs struct {
	Prompt string `json:"prompt"`
}

// VideoprismTextEmbedComponents are the components of "videoprism/text.embed"; nil takes the default.
type VideoprismTextEmbedComponents struct {
	Model *Component `json:"model,omitempty"`
}

// VideoprismTextEmbedResult is the result of "videoprism/text.embed".
type VideoprismTextEmbedResult struct {
	Embedding *Embedding
	// Request is the request as run, with defaults and the seed filled in.
	Request VideoprismTextEmbed
}

func (VideoprismTextEmbed) kind() string { return "videoprism/text.embed" }

func (r VideoprismTextEmbed) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (VideoprismTextEmbed) newResult(r *Result) (*VideoprismTextEmbedResult, error) {
	result := &VideoprismTextEmbedResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Embedding, _ = r.Outputs["embedding"].(*Embedding)
	return result, nil
}

// VideoprismVideoEmbed is a request of "videoprism/video.embed".
type VideoprismVideoEmbed struct {
	Inputs     VideoprismVideoEmbedInputs     `json:"inputs"`
	Formats    EmbeddingFormats               `json:"formats,omitzero"`
	Components VideoprismVideoEmbedComponents `json:"components,omitzero"`
}

// VideoprismVideoEmbedInputs are the inputs of "videoprism/video.embed"; nil takes the default.
type VideoprismVideoEmbedInputs struct {
	Videos []VideoInput `json:"videos"`
}

// VideoprismVideoEmbedComponents are the components of "videoprism/video.embed"; nil takes the default.
type VideoprismVideoEmbedComponents struct {
	Model *Component `json:"model,omitempty"`
}

// VideoprismVideoEmbedResult is the result of "videoprism/video.embed".
type VideoprismVideoEmbedResult struct {
	Embedding *Embedding
	// Request is the request as run, with defaults and the seed filled in.
	Request VideoprismVideoEmbed
}

func (VideoprismVideoEmbed) kind() string { return "videoprism/video.embed" }

func (r VideoprismVideoEmbed) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (VideoprismVideoEmbed) newResult(r *Result) (*VideoprismVideoEmbedResult, error) {
	result := &VideoprismVideoEmbedResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Embedding, _ = r.Outputs["embedding"].(*Embedding)
	return result, nil
}

// VitmatteImageMatte is a request of "vitmatte/image.matte".
type VitmatteImageMatte struct {
	Inputs     VitmatteImageMatteInputs     `json:"inputs"`
	Formats    ImageFormats                 `json:"formats,omitzero"`
	Components VitmatteImageMatteComponents `json:"components,omitzero"`
}

// VitmatteImageMatteInputs are the inputs of "vitmatte/image.matte"; nil takes the default.
type VitmatteImageMatteInputs struct {
	Images       []Media `json:"images"`
	InputSize    *int    `json:"inputSize,omitempty"`
	Masks        []Media `json:"masks"`
	TrimapRadius *int    `json:"trimapRadius,omitempty"`
}

// VitmatteImageMatteComponents are the components of "vitmatte/image.matte"; nil takes the default.
type VitmatteImageMatteComponents struct {
	Model *Component `json:"model,omitempty"`
}

// VitmatteImageMatteResult is the result of "vitmatte/image.matte".
type VitmatteImageMatteResult struct {
	Image *Image
	Mask  *Image
	// Request is the request as run, with defaults and the seed filled in.
	Request VitmatteImageMatte
}

func (VitmatteImageMatte) kind() string { return "vitmatte/image.matte" }

func (r VitmatteImageMatte) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (VitmatteImageMatte) newResult(r *Result) (*VitmatteImageMatteResult, error) {
	result := &VitmatteImageMatteResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Image, _ = r.Outputs["image"].(*Image)
	result.Mask, _ = r.Outputs["mask"].(*Image)
	return result, nil
}

// VoiceIsolatorAudioEnhance is a request of "voice_isolator/audio.enhance".
type VoiceIsolatorAudioEnhance struct {
	Inputs     VoiceIsolatorAudioEnhanceInputs     `json:"inputs"`
	Formats    AudioFormats                        `json:"formats,omitzero"`
	Components VoiceIsolatorAudioEnhanceComponents `json:"components,omitzero"`
}

// VoiceIsolatorAudioEnhanceInputs are the inputs of "voice_isolator/audio.enhance"; nil takes the default.
type VoiceIsolatorAudioEnhanceInputs struct {
	Audios []Media `json:"audios"`
}

// VoiceIsolatorAudioEnhanceComponents are the components of "voice_isolator/audio.enhance"; nil takes the default.
type VoiceIsolatorAudioEnhanceComponents struct {
	Model *Component `json:"model,omitempty"`
}

// VoiceIsolatorAudioEnhanceResult is the result of "voice_isolator/audio.enhance".
type VoiceIsolatorAudioEnhanceResult struct {
	Audio *Audio
	// Request is the request as run, with defaults and the seed filled in.
	Request VoiceIsolatorAudioEnhance
}

func (VoiceIsolatorAudioEnhance) kind() string { return "voice_isolator/audio.enhance" }

func (r VoiceIsolatorAudioEnhance) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (VoiceIsolatorAudioEnhance) newResult(r *Result) (*VoiceIsolatorAudioEnhanceResult, error) {
	result := &VoiceIsolatorAudioEnhanceResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Audio, _ = r.Outputs["audio"].(*Audio)
	return result, nil
}

// Voxcpm2AudioSpeech is a request of "voxcpm2/audio.speech".
type Voxcpm2AudioSpeech struct {
	Inputs     Voxcpm2AudioSpeechInputs     `json:"inputs"`
	Formats    AudioFormats                 `json:"formats,omitzero"`
	Components Voxcpm2AudioSpeechComponents `json:"components,omitzero"`
}

// Voxcpm2AudioSpeechInputs are the inputs of "voxcpm2/audio.speech"; nil takes the default.
type Voxcpm2AudioSpeechInputs struct {
	CFGScale   *float64         `json:"cfgScale,omitempty"`
	Instruct   *string          `json:"instruct,omitempty"`
	MaxTokens  *int             `json:"maxTokens,omitempty"`
	Prompt     string           `json:"prompt"`
	References []VoiceReference `json:"references,omitempty"`
	Seed       *int64           `json:"seed,omitempty"`
	Steps      *int             `json:"steps,omitempty"`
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
	Formats    AudioFormats                `json:"formats,omitzero"`
	Components Yue2AudioGenerateComponents `json:"components,omitzero"`
}

// Yue2AudioGenerateInputs are the inputs of "yue2/audio.generate"; nil takes the default.
type Yue2AudioGenerateInputs struct {
	AbcRepetitionPenalty      *float64 `json:"abcRepetitionPenalty,omitempty"`
	AbcTemperature            *float64 `json:"abcTemperature,omitempty"`
	AbcTopK                   *int     `json:"abcTopK,omitempty"`
	AbcTopP                   *float64 `json:"abcTopP,omitempty"`
	BPM                       *int     `json:"bpm,omitempty"`
	CFGScale                  *float64 `json:"cfgScale,omitempty"`
	Lyrics                    string   `json:"lyrics"`
	LyricsCFGScale            *float64 `json:"lyricsCfgScale,omitempty"`
	MaxDuration               *float64 `json:"maxDuration,omitempty"`
	Mode                      *string  `json:"mode,omitempty"`
	Prompt                    string   `json:"prompt"`
	Seed                      *int64   `json:"seed,omitempty"`
	SemanticRepetitionPenalty *float64 `json:"semanticRepetitionPenalty,omitempty"`
	SemanticTemperature       *float64 `json:"semanticTemperature,omitempty"`
	SemanticTopK              *int     `json:"semanticTopK,omitempty"`
	SemanticTopP              *float64 `json:"semanticTopP,omitempty"`
	Steps                     *int     `json:"steps,omitempty"`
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

// YunetImageDetect is a request of "yunet/image.detect".
type YunetImageDetect struct {
	Inputs     YunetImageDetectInputs     `json:"inputs"`
	Formats    FacesFormats               `json:"formats,omitzero"`
	Components YunetImageDetectComponents `json:"components,omitzero"`
}

// YunetImageDetectInputs are the inputs of "yunet/image.detect"; nil takes the default.
type YunetImageDetectInputs struct {
	Images         []Media  `json:"images"`
	ScoreThreshold *float64 `json:"scoreThreshold,omitempty"`
}

// YunetImageDetectComponents are the components of "yunet/image.detect"; nil takes the default.
type YunetImageDetectComponents struct {
	Model *Component `json:"model,omitempty"`
}

// YunetImageDetectResult is the result of "yunet/image.detect".
type YunetImageDetectResult struct {
	Faces *Faces
	// Request is the request as run, with defaults and the seed filled in.
	Request YunetImageDetect
}

func (YunetImageDetect) kind() string { return "yunet/image.detect" }

func (r YunetImageDetect) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }

func (YunetImageDetect) newResult(r *Result) (*YunetImageDetectResult, error) {
	result := &YunetImageDetectResult{}
	if err := json.Unmarshal(r.Request, &result.Request); err != nil {
		return nil, err
	}
	result.Faces, _ = r.Outputs["faces"].(*Faces)
	return result, nil
}

// ZImageImageGenerate is a request of "z_image/image.generate".
type ZImageImageGenerate struct {
	Inputs     ZImageImageGenerateInputs     `json:"inputs"`
	Formats    ImageFormats                  `json:"formats,omitzero"`
	Components ZImageImageGenerateComponents `json:"components,omitzero"`
}

// ZImageImageGenerateInputs are the inputs of "z_image/image.generate"; nil takes the default.
type ZImageImageGenerateInputs struct {
	CFGScale  *float64 `json:"cfgScale,omitempty"`
	Eta       *float64 `json:"eta,omitempty"`
	Height    int      `json:"height"`
	Prompt    string   `json:"prompt"`
	Sampler   *string  `json:"sampler,omitempty"`
	Scheduler *string  `json:"scheduler,omitempty"`
	Seed      *int64   `json:"seed,omitempty"`
	Shift     *float64 `json:"shift,omitempty"`
	Steps     *int     `json:"steps,omitempty"`
	Width     int      `json:"width"`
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
	Formats    AudioFormats                `json:"formats,omitzero"`
	Components Zonos2AudioSpeechComponents `json:"components,omitzero"`
}

// Zonos2AudioSpeechInputs are the inputs of "zonos2/audio.speech"; nil takes the default.
type Zonos2AudioSpeechInputs struct {
	AccurateMode           *bool            `json:"accurateMode,omitempty"`
	CleanSpeakerBackground *bool            `json:"cleanSpeakerBackground,omitempty"`
	MaxTokens              *int             `json:"maxTokens,omitempty"`
	MinP                   *float64         `json:"minP,omitempty"`
	Prompt                 string           `json:"prompt"`
	References             []VoiceReference `json:"references"`
	RepetitionCodebooks    *int             `json:"repetitionCodebooks,omitempty"`
	RepetitionPenalty      *float64         `json:"repetitionPenalty,omitempty"`
	RepetitionWindow       *int             `json:"repetitionWindow,omitempty"`
	Seed                   *int64           `json:"seed,omitempty"`
	SpeakingRateBucket     *int             `json:"speakingRateBucket,omitempty"`
	Temperature            *float64         `json:"temperature,omitempty"`
	TopK                   *int             `json:"topK,omitempty"`
	TopP                   *float64         `json:"topP,omitempty"`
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
	Formats    AudioFormats                `json:"formats,omitzero"`
	Components Zonos3AudioSpeechComponents `json:"components,omitzero"`
}

// Zonos3AudioSpeechInputs are the inputs of "zonos3/audio.speech"; nil takes the default.
type Zonos3AudioSpeechInputs struct {
	CFGScale            *float64         `json:"cfgScale,omitempty"`
	Fmax                *float64         `json:"fmax,omitempty"`
	Language            *string          `json:"language,omitempty"`
	Loudness            *float64         `json:"loudness,omitempty"`
	MaxTokens           *int             `json:"maxTokens,omitempty"`
	MinP                *float64         `json:"minP,omitempty"`
	Prompt              string           `json:"prompt"`
	References          []VoiceReference `json:"references,omitempty"`
	RepetitionCodebooks *int             `json:"repetitionCodebooks,omitempty"`
	RepetitionPenalty   *float64         `json:"repetitionPenalty,omitempty"`
	RepetitionWindow    *int             `json:"repetitionWindow,omitempty"`
	Seed                *int64           `json:"seed,omitempty"`
	SpeakingRate        *float64         `json:"speakingRate,omitempty"`
	Temperature         *float64         `json:"temperature,omitempty"`
	TopK                *int             `json:"topK,omitempty"`
	TopP                *float64         `json:"topP,omitempty"`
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
