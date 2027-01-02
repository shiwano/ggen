<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

/**
 * The PHPStan types of each kind's request and result, by the kind's request schema name:
 * `<Name>Inputs`, `<Name>Formats`, `<Name>Components`, `<Name>Result` under the
 * default `formats`, and for a `video.*` operation `<Name>VideoFramesResult`, `<Name>FramesResult`,
 * `<Name>FrameResult` and `<Name>AudioResult` under `formats` with `frames`, `images`, `image` and
 * `audio`. `KindMap` maps each kind to them, with the result under `formats` with each of those keys as `<key>Result`.
 *
 * @phpstan-type Media string|\SplFileInfo|array{path: string}|array{upload: string}
 * @phpstan-type GuideMedia array{frame: int, path: string}|array{frame: int, upload: string}
 * @phpstan-type VideoInput Media|array{frames: list<Media>, fps: float|int, audio?: Media}
 * @phpstan-type Take array{text: string, audio: Media}
 * @phpstan-type VoiceReference array{audio: Media, text?: string}
 * @phpstan-type Lora array{file: string, sha256?: string, strength?: float|int, url?: string}
 * @phpstan-type Component array{sha256?: never, url?: never}|array{file: string, sha256?: string, url?: string}
 * @phpstan-type ComponentWithLoras array{loras?: list<Lora>, sha256?: never, url?: never}|array{file: string, loras?: list<Lora>, sha256?: string, url?: string}
 * @phpstan-type Point array{x: int, y: int, foreground?: bool}
 * @phpstan-type Box array{x0: int, y0: int, x1: int, y1: int}
 * @phpstan-type AceStepAudioGenerateInputs array{bpm?: int, cfgScale?: float|int, duration?: int, keyscale?: string, language?: string, lmCfgScale?: float|int, lmRepetitionPenalty?: float|int, lmTemperature?: float|int, lmTopK?: int, lmTopP?: float|int, lyrics?: string, negativePrompt?: string, prompt: string, sampler?: 'euler'|'heun', seed?: int, shift?: float|int, steps?: int, thinking?: bool, timesignature?: string}
 * @phpstan-type AceStepAudioGenerateFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type AceStepAudioGenerateComponents array{model?: Component}
 * @phpstan-type AceStepAudioGenerateResult Result<array{audio: Audio}>
 * @phpstan-type AnimaImageGenerateInputs array{cfgScale?: float|int, eta?: float|int, height: int, negativePrompt?: string, prompt: string, sampler?: 'euler'|'euler_a'|'heun'|'dpm2'|'dpm++2s_a'|'dpm++2m'|'dpm++2mv2'|'ipndm'|'ipndm_v'|'lcm'|'ddim_trailing'|'tcd'|'res_multistep'|'res_2s'|'er_sde'|'euler_cfg_pp'|'euler_ge'|'lms', scheduler?: 'discrete'|'karras'|'exponential'|'sgm_uniform'|'simple'|'smoothstep'|'kl_optimal'|'lcm'|'bong_tangent'|'ltx2'|'logit_normal'|'flux2'|'flux'|'beta'|'llada_image', seed?: int, shift?: float|int, steps?: int, width: int}
 * @phpstan-type AnimaImageGenerateFormats array{image?: 'png'}
 * @phpstan-type AnimaImageGenerateComponents array{diffusionModel?: ComponentWithLoras, llm?: Component, vae?: Component}
 * @phpstan-type AnimaImageGenerateResult Result<array{image: Image}>
 * @phpstan-type AnylineImageLineartInputs array{images: list<Media>, inputSize?: int, lowerBound?: int, minSize?: int, upperBound?: int}
 * @phpstan-type AnylineImageLineartFormats array{image?: 'png'}
 * @phpstan-type AnylineImageLineartComponents array{model?: Component}
 * @phpstan-type AnylineImageLineartResult Result<array{image: Image}>
 * @phpstan-type BeatThisAudioBeatsInputs array{audios: list<Media>}
 * @phpstan-type BeatThisAudioBeatsFormats array{beats?: 'json'}
 * @phpstan-type BeatThisAudioBeatsComponents array{model?: Component}
 * @phpstan-type BeatThisAudioBeatsResult Result<array{beats: Beats}>
 * @phpstan-type Ben2ImageMatteInputs array{images: list<Media>, inputSize?: int, refineForeground?: bool}
 * @phpstan-type Ben2ImageMatteFormats array{image?: 'png'}
 * @phpstan-type Ben2ImageMatteComponents array{model?: Component}
 * @phpstan-type Ben2ImageMatteResult Result<array{image: Image, mask: Image}>
 * @phpstan-type BirefnetImageMatteInputs array{images: list<Media>, inputSize?: int}
 * @phpstan-type BirefnetImageMatteFormats array{image?: 'png'}
 * @phpstan-type BirefnetImageMatteComponents array{model?: Component}
 * @phpstan-type BirefnetImageMatteResult Result<array{image: Image, mask: Image}>
 * @phpstan-type BirefnetMattingImageMatteInputs array{images: list<Media>, inputSize?: int}
 * @phpstan-type BirefnetMattingImageMatteFormats array{image?: 'png'}
 * @phpstan-type BirefnetMattingImageMatteComponents array{model?: Component}
 * @phpstan-type BirefnetMattingImageMatteResult Result<array{image: Image, mask: Image}>
 * @phpstan-type BsRoformerAudioSeparateInputs array{audios: list<Media>}
 * @phpstan-type BsRoformerAudioSeparateFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type BsRoformerAudioSeparateComponents array{model?: Component}
 * @phpstan-type BsRoformerAudioSeparateResult Result<array{instrumental: Audio, vocals: Audio}>
 * @phpstan-type ChatterboxAudioRevoiceInputs array{audios: list<Media>, flowCfgScale?: float|int, references: list<VoiceReference>, seed?: int, steps?: int}
 * @phpstan-type ChatterboxAudioRevoiceFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type ChatterboxAudioRevoiceComponents array{model?: Component}
 * @phpstan-type ChatterboxAudioRevoiceResult Result<array{audio: Audio}>
 * @phpstan-type ChatterboxAudioSpeechInputs array{cfgScale?: float|int, exaggeration?: float|int, flowCfgScale?: float|int, language?: 'ar'|'da'|'de'|'el'|'en'|'es'|'fi'|'fr'|'hi'|'it'|'ja'|'ko'|'ms'|'nl'|'no'|'pl'|'pt'|'sv'|'sw'|'tr'|'zh', maxTokens?: int, minP?: float|int, prompt: string, references: list<VoiceReference>, repetitionPenalty?: float|int, seed?: int, temperature?: float|int, topP?: float|int}
 * @phpstan-type ChatterboxAudioSpeechFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type ChatterboxAudioSpeechComponents array{model?: Component}
 * @phpstan-type ChatterboxAudioSpeechResult Result<array{audio: Audio}>
 * @phpstan-type CohereAsr2AudioTranscribeInputs array{audios: list<Media>, language?: 'ar'|'de'|'el'|'en'|'es'|'fr'|'it'|'ja'|'ko'|'nl'|'pl'|'pt'|'vi'|'zh', maxTokens?: int, numBeams?: int, timestamps?: bool, transcriptMode?: 'verbatim'|'clean'}
 * @phpstan-type CohereAsr2AudioTranscribeFormats array{transcript?: 'json'}
 * @phpstan-type CohereAsr2AudioTranscribeComponents array{model?: Component}
 * @phpstan-type CohereAsr2AudioTranscribeResult Result<array{transcript: Transcript}>
 * @phpstan-type Cosyvoice3AudioRevoiceInputs array{audios: list<Media>, references: list<VoiceReference>, seed?: int, speed?: float|int, steps?: int}
 * @phpstan-type Cosyvoice3AudioRevoiceFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type Cosyvoice3AudioRevoiceComponents array{model?: Component}
 * @phpstan-type Cosyvoice3AudioRevoiceResult Result<array{audio: Audio}>
 * @phpstan-type Cosyvoice3AudioSpeechInputs array{instruct?: string, prompt: string, references: list<VoiceReference>, seed?: int, speed?: float|int, steps?: int, topK?: int}
 * @phpstan-type Cosyvoice3AudioSpeechFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type Cosyvoice3AudioSpeechComponents array{model?: Component}
 * @phpstan-type Cosyvoice3AudioSpeechResult Result<array{audio: Audio}>
 * @phpstan-type Cotracker3VideoTrackInputs array{points: list<Point>, videos: list<VideoInput>}
 * @phpstan-type Cotracker3VideoTrackFormats array{trajectories?: 'json'}
 * @phpstan-type Cotracker3VideoTrackComponents array{model?: Component}
 * @phpstan-type Cotracker3VideoTrackResult Result<array{trajectories: Trajectories}>
 * @phpstan-type DdcolorImageColorizeInputs array{images: list<Media>}
 * @phpstan-type DdcolorImageColorizeFormats array{image?: 'png'}
 * @phpstan-type DdcolorImageColorizeComponents array{model?: Component}
 * @phpstan-type DdcolorImageColorizeResult Result<array{image: Image}>
 * @phpstan-type DepthAnything3ImageGeometryInputs array{images: list<Media>, inputSize?: int}
 * @phpstan-type DepthAnything3ImageGeometryFormats array{raster?: 'f32'}
 * @phpstan-type DepthAnything3ImageGeometryComponents array{model?: Component}
 * @phpstan-type DepthAnything3ImageGeometryResult Result<array{confidence: Raster, depth: Raster, intrinsics: Intrinsics, points: Raster}>
 * @phpstan-type DepthAnything3VideoVideoGeometryInputs array{inputSize?: int, videos: list<VideoInput>, window?: int}
 * @phpstan-type DepthAnything3VideoVideoGeometryFormats array{raster?: 'f32'}
 * @phpstan-type DepthAnything3VideoVideoGeometryComponents array{model?: Component}
 * @phpstan-type DepthAnything3VideoVideoGeometryResult Result<array{cameras: Cameras, depth: Raster, points: Raster}>
 * @phpstan-type Dinov2ImageEmbedInputs array{images: list<Media>}
 * @phpstan-type Dinov2ImageEmbedFormats array{embedding?: 'json'}
 * @phpstan-type Dinov2ImageEmbedComponents array{model?: Component}
 * @phpstan-type Dinov2ImageEmbedResult Result<array{embedding: Embedding}>
 * @phpstan-type DwposeImagePoseInputs array{boxes?: list<Box>, drawBody?: bool, drawFace?: bool, drawHands?: bool, images: list<Media>, scoreThreshold?: float|int}
 * @phpstan-type DwposeImagePoseFormats array{poses?: 'json'}
 * @phpstan-type DwposeImagePoseComponents array{model?: Component}
 * @phpstan-type DwposeImagePoseResult Result<array{image: Image, poses: Poses}>
 * @phpstan-type FgtVideoInpaintInputs array{maskGrow?: int, masks: list<VideoInput>, trackIds?: list<int>, videos: list<VideoInput>}
 * @phpstan-type FgtVideoInpaintFormats array{audio?: never, frame?: never, frames?: list<int>, image?: never, images?: never, video?: 'webm'}|array{audio?: never, frame?: never, frames?: never, image?: never, images: 'png', video?: never}|array{audio?: never, frame: int, frames?: never, image: 'png', images?: never, video?: never}|array{audio: 'wav'|'ogg', frame?: never, frames?: never, image?: never, images?: never, video?: never}
 * @phpstan-type FgtVideoInpaintComponents array{flowModel?: Component, model?: Component}
 * @phpstan-type FgtVideoInpaintResult Result<array{video: Video}>
 * @phpstan-type FgtVideoInpaintVideoFramesResult Result<array{frames: Images, video: Video}>
 * @phpstan-type FgtVideoInpaintFramesResult Result<array{frames: Images}>
 * @phpstan-type FgtVideoInpaintFrameResult Result<array{image: Image}>
 * @phpstan-type FgtVideoInpaintAudioResult Result<array{audio?: Audio}>
 * @phpstan-type Fibo2ImageEditInputs array{cfgScale?: float|int, eta?: float|int, height: int, images: list<Media>, negativePrompt?: string, prompt: string, sampler?: 'euler'|'euler_a'|'heun'|'dpm2'|'dpm++2s_a'|'dpm++2m'|'dpm++2mv2'|'ipndm'|'ipndm_v'|'lcm'|'ddim_trailing'|'tcd'|'res_multistep'|'res_2s'|'er_sde'|'euler_cfg_pp'|'euler_ge'|'lms', scheduler?: 'discrete'|'karras'|'exponential'|'sgm_uniform'|'simple'|'smoothstep'|'kl_optimal'|'lcm'|'bong_tangent'|'ltx2'|'logit_normal'|'flux2'|'flux'|'beta'|'llada_image', seed?: int, shift?: float|int, steps?: int, width: int}
 * @phpstan-type Fibo2ImageEditFormats array{image?: 'png'}
 * @phpstan-type Fibo2ImageEditComponents array{diffusionModel?: ComponentWithLoras, llm?: Component, vae?: Component}
 * @phpstan-type Fibo2ImageEditResult Result<array{image: Image}>
 * @phpstan-type Fibo2ImageGenerateInputs array{cfgScale?: float|int, eta?: float|int, height: int, negativePrompt?: string, prompt: string, sampler?: 'euler'|'euler_a'|'heun'|'dpm2'|'dpm++2s_a'|'dpm++2m'|'dpm++2mv2'|'ipndm'|'ipndm_v'|'lcm'|'ddim_trailing'|'tcd'|'res_multistep'|'res_2s'|'er_sde'|'euler_cfg_pp'|'euler_ge'|'lms', scheduler?: 'discrete'|'karras'|'exponential'|'sgm_uniform'|'simple'|'smoothstep'|'kl_optimal'|'lcm'|'bong_tangent'|'ltx2'|'logit_normal'|'flux2'|'flux'|'beta'|'llada_image', seed?: int, shift?: float|int, steps?: int, width: int}
 * @phpstan-type Fibo2ImageGenerateFormats array{image?: 'png'}
 * @phpstan-type Fibo2ImageGenerateComponents array{diffusionModel?: ComponentWithLoras, llm?: Component, vae?: Component}
 * @phpstan-type Fibo2ImageGenerateResult Result<array{image: Image}>
 * @phpstan-type FishDrama3AudioSpeechInputs array{maxFrames?: int, previousTakes?: list<Take>, prompt: string, references?: list<VoiceReference>, seed?: int, shortenLongPauses?: bool, temperature?: float|int, topK?: int, topP?: float|int}
 * @phpstan-type FishDrama3AudioSpeechFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type FishDrama3AudioSpeechComponents array{asr?: Component, model?: Component}
 * @phpstan-type FishDrama3AudioSpeechResult Result<array{audio: Audio}>
 * @phpstan-type Flux3ImageEditInputs array{cfgScale?: float|int, eta?: float|int, height: int, images: list<Media>, prompt: string, sampler?: 'euler'|'euler_a'|'heun'|'dpm2'|'dpm++2s_a'|'dpm++2m'|'dpm++2mv2'|'ipndm'|'ipndm_v'|'lcm'|'ddim_trailing'|'tcd'|'res_multistep'|'res_2s'|'er_sde'|'euler_cfg_pp'|'euler_ge'|'lms', scheduler?: 'discrete'|'karras'|'exponential'|'sgm_uniform'|'simple'|'smoothstep'|'kl_optimal'|'lcm'|'bong_tangent'|'ltx2'|'logit_normal'|'flux2'|'flux'|'beta'|'llada_image', seed?: int, shift?: float|int, steps?: int, width: int}
 * @phpstan-type Flux3ImageEditFormats array{image?: 'png'}
 * @phpstan-type Flux3ImageEditComponents array{diffusionModel?: ComponentWithLoras, llm?: Component, vae?: Component}
 * @phpstan-type Flux3ImageEditResult Result<array{image: Image}>
 * @phpstan-type Flux3ImageGenerateInputs array{cfgScale?: float|int, eta?: float|int, height: int, prompt: string, sampler?: 'euler'|'euler_a'|'heun'|'dpm2'|'dpm++2s_a'|'dpm++2m'|'dpm++2mv2'|'ipndm'|'ipndm_v'|'lcm'|'ddim_trailing'|'tcd'|'res_multistep'|'res_2s'|'er_sde'|'euler_cfg_pp'|'euler_ge'|'lms', scheduler?: 'discrete'|'karras'|'exponential'|'sgm_uniform'|'simple'|'smoothstep'|'kl_optimal'|'lcm'|'bong_tangent'|'ltx2'|'logit_normal'|'flux2'|'flux'|'beta'|'llada_image', seed?: int, shift?: float|int, steps?: int, width: int}
 * @phpstan-type Flux3ImageGenerateFormats array{image?: 'png'}
 * @phpstan-type Flux3ImageGenerateComponents array{diffusionModel?: ComponentWithLoras, llm?: Component, vae?: Component}
 * @phpstan-type Flux3ImageGenerateResult Result<array{image: Image}>
 * @phpstan-type GitImageCaptionInputs array{images: list<Media>}
 * @phpstan-type GitImageCaptionFormats array{caption?: 'json'}
 * @phpstan-type GitImageCaptionComponents array{model?: Component}
 * @phpstan-type GitImageCaptionResult Result<array{caption: Caption}>
 * @phpstan-type GitVatexVideoCaptionInputs array{videos: list<VideoInput>}
 * @phpstan-type GitVatexVideoCaptionFormats array{caption?: 'json'}
 * @phpstan-type GitVatexVideoCaptionComponents array{model?: Component}
 * @phpstan-type GitVatexVideoCaptionResult Result<array{caption: Caption}>
 * @phpstan-type HtdemucsAudioSeparateInputs array{audios: list<Media>}
 * @phpstan-type HtdemucsAudioSeparateFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type HtdemucsAudioSeparateComponents array{model?: Component}
 * @phpstan-type HtdemucsAudioSeparateResult Result<array{bass: Audio, drums: Audio, other: Audio, vocals: Audio}>
 * @phpstan-type Ideogram4ImageGenerateInputs array{cfgScale?: float|int, eta?: float|int, height: int, prompt: string, sampler?: 'euler'|'euler_a'|'heun'|'dpm2'|'dpm++2s_a'|'dpm++2m'|'dpm++2mv2'|'ipndm'|'ipndm_v'|'lcm'|'ddim_trailing'|'tcd'|'res_multistep'|'res_2s'|'er_sde'|'euler_cfg_pp'|'euler_ge'|'lms', scheduler?: 'discrete'|'karras'|'exponential'|'sgm_uniform'|'simple'|'smoothstep'|'kl_optimal'|'lcm'|'bong_tangent'|'ltx2'|'logit_normal'|'flux2'|'flux'|'beta'|'llada_image', seed?: int, shift?: float|int, steps?: int, width: int}
 * @phpstan-type Ideogram4ImageGenerateFormats array{image?: 'png'}
 * @phpstan-type Ideogram4ImageGenerateComponents array{diffusionModel?: ComponentWithLoras, llm?: Component, uncondDiffusionModel?: Component, vae?: Component}
 * @phpstan-type Ideogram4ImageGenerateResult Result<array{image: Image}>
 * @phpstan-type IrodoriTtsAudioSpeechInputs array{captionCfgScale?: float|int, cfgMaxT?: float|int, cfgMinT?: float|int, cfgMode?: 'independent'|'joint'|'alternating', duration?: float|int, durationScale?: float|int, instruct?: string, prompt: string, references?: list<VoiceReference>, scheduler?: 'linear'|'sway', seed?: int, speakerCfgScale?: float|int, steps?: int, swayCoefficient?: float|int, textCfgScale?: float|int}
 * @phpstan-type IrodoriTtsAudioSpeechFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type IrodoriTtsAudioSpeechComponents array{model?: Component}
 * @phpstan-type IrodoriTtsAudioSpeechResult Result<array{audio: Audio}>
 * @phpstan-type KandinskyImagesrImageUpscaleInputs array{images: list<Media>, scale?: int}
 * @phpstan-type KandinskyImagesrImageUpscaleFormats array{image?: 'png'}
 * @phpstan-type KandinskyImagesrImageUpscaleComponents array{diffusionModel?: Component, vae?: Component}
 * @phpstan-type KandinskyImagesrImageUpscaleResult Result<array{image: Image}>
 * @phpstan-type Krea2ImageGenerateInputs array{cfgScale?: float|int, eta?: float|int, height: int, prompt: string, sampler?: 'euler'|'euler_a'|'heun'|'dpm2'|'dpm++2s_a'|'dpm++2m'|'dpm++2mv2'|'ipndm'|'ipndm_v'|'lcm'|'ddim_trailing'|'tcd'|'res_multistep'|'res_2s'|'er_sde'|'euler_cfg_pp'|'euler_ge'|'lms', scheduler?: 'discrete'|'karras'|'exponential'|'sgm_uniform'|'simple'|'smoothstep'|'kl_optimal'|'lcm'|'bong_tangent'|'ltx2'|'logit_normal'|'flux2'|'flux'|'beta'|'llada_image', seed?: int, shift?: float|int, steps?: int, width: int}
 * @phpstan-type Krea2ImageGenerateFormats array{image?: 'png'}
 * @phpstan-type Krea2ImageGenerateComponents array{diffusionModel?: ComponentWithLoras, llm?: Component, vae?: Component}
 * @phpstan-type Krea2ImageGenerateResult Result<array{image: Image}>
 * @phpstan-type LamaImageInpaintInputs array{cropPadding?: int, images: list<Media>, masks: list<Media>}
 * @phpstan-type LamaImageInpaintFormats array{image?: 'png'}
 * @phpstan-type LamaImageInpaintComponents array{model?: Component}
 * @phpstan-type LamaImageInpaintResult Result<array{image: Image}>
 * @phpstan-type Ltx2VideoGenerateInputs array{cfgScale?: float|int, duration?: float|int, eta?: float|int, fps?: int, height: int, imageStrength?: float|int, images?: list<Media>, length?: int, negativePrompt?: string, prompt: string, sampler?: 'euler'|'euler_a'|'heun'|'dpm2'|'dpm++2s_a'|'dpm++2m'|'dpm++2mv2'|'ipndm'|'ipndm_v'|'lcm'|'ddim_trailing'|'tcd'|'res_multistep'|'res_2s'|'er_sde'|'euler_cfg_pp'|'euler_ge'|'lms', scheduler?: 'ltx2', seed?: int, steps?: int, width: int}
 * @phpstan-type Ltx2VideoGenerateFormats array{audio?: never, frame?: never, frames?: list<int>, image?: never, images?: never, video?: 'webm'}|array{audio?: never, frame?: never, frames?: never, image?: never, images: 'png', video?: never}|array{audio?: never, frame: int, frames?: never, image: 'png', images?: never, video?: never}|array{audio: 'wav'|'ogg', frame?: never, frames?: never, image?: never, images?: never, video?: never}
 * @phpstan-type Ltx2VideoGenerateComponents array{audioVae?: Component, diffusionModel?: ComponentWithLoras, embeddingsConnectors?: Component, llm?: Component, vae?: Component}
 * @phpstan-type Ltx2VideoGenerateResult Result<array{video: Video}>
 * @phpstan-type Ltx2VideoGenerateVideoFramesResult Result<array{frames: Images, video: Video}>
 * @phpstan-type Ltx2VideoGenerateFramesResult Result<array{frames: Images}>
 * @phpstan-type Ltx2VideoGenerateFrameResult Result<array{image: Image}>
 * @phpstan-type Ltx2VideoGenerateAudioResult Result<array{audio: Audio}>
 * @phpstan-type Ltx2BaseVideoGenerateInputs array{cfgScale?: float|int, duration?: float|int, eta?: float|int, fps?: int, height: int, imageStrength?: float|int, images?: list<Media>, length?: int, negativePrompt?: string, prompt: string, sampler?: 'euler'|'euler_a'|'heun'|'dpm2'|'dpm++2s_a'|'dpm++2m'|'dpm++2mv2'|'ipndm'|'ipndm_v'|'lcm'|'ddim_trailing'|'tcd'|'res_multistep'|'res_2s'|'er_sde'|'euler_cfg_pp'|'euler_ge'|'lms', scheduler?: 'discrete'|'karras'|'exponential'|'sgm_uniform'|'simple'|'smoothstep'|'kl_optimal'|'lcm'|'bong_tangent'|'ltx2'|'logit_normal'|'flux2'|'flux'|'beta'|'llada_image', seed?: int, shift?: float|int, steps?: int, width: int}
 * @phpstan-type Ltx2BaseVideoGenerateFormats array{audio?: never, frame?: never, frames?: list<int>, image?: never, images?: never, video?: 'webm'}|array{audio?: never, frame?: never, frames?: never, image?: never, images: 'png', video?: never}|array{audio?: never, frame: int, frames?: never, image: 'png', images?: never, video?: never}|array{audio: 'wav'|'ogg', frame?: never, frames?: never, image?: never, images?: never, video?: never}
 * @phpstan-type Ltx2BaseVideoGenerateComponents array{audioVae?: Component, diffusionModel?: ComponentWithLoras, embeddingsConnectors?: Component, llm?: Component, vae?: Component}
 * @phpstan-type Ltx2BaseVideoGenerateResult Result<array{video: Video}>
 * @phpstan-type Ltx2BaseVideoGenerateVideoFramesResult Result<array{frames: Images, video: Video}>
 * @phpstan-type Ltx2BaseVideoGenerateFramesResult Result<array{frames: Images}>
 * @phpstan-type Ltx2BaseVideoGenerateFrameResult Result<array{image: Image}>
 * @phpstan-type Ltx2BaseVideoGenerateAudioResult Result<array{audio: Audio}>
 * @phpstan-type Meanvc2AudioRevoiceInputs array{audios: list<Media>, references: list<VoiceReference>, seed?: int}
 * @phpstan-type Meanvc2AudioRevoiceFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type Meanvc2AudioRevoiceComponents array{model?: Component}
 * @phpstan-type Meanvc2AudioRevoiceResult Result<array{audio: Audio}>
 * @phpstan-type MinimaxH3VideoGenerateInputs array{cfgScale?: float|int, duration?: float|int, eta?: float|int, fps?: int, height: int, images?: list<Media>, length?: int, prompt: string, sampler?: 'euler'|'euler_a'|'heun'|'dpm2'|'dpm++2s_a'|'dpm++2m'|'dpm++2mv2'|'ipndm'|'ipndm_v'|'lcm'|'ddim_trailing'|'tcd'|'res_multistep'|'res_2s'|'er_sde'|'euler_cfg_pp'|'euler_ge'|'lms', scheduler?: 'discrete'|'karras'|'exponential'|'sgm_uniform'|'simple'|'smoothstep'|'kl_optimal'|'lcm'|'bong_tangent'|'ltx2'|'logit_normal'|'flux2'|'flux'|'beta'|'llada_image', seed?: int, shift?: float|int, steps?: int, width: int}
 * @phpstan-type MinimaxH3VideoGenerateFormats array{audio?: never, frame?: never, frames?: list<int>, image?: never, images?: never, video?: 'webm'}|array{audio?: never, frame?: never, frames?: never, image?: never, images: 'png', video?: never}|array{audio?: never, frame: int, frames?: never, image: 'png', images?: never, video?: never}|array{audio: 'wav'|'ogg', frame?: never, frames?: never, image?: never, images?: never, video?: never}
 * @phpstan-type MinimaxH3VideoGenerateComponents array{audioVae?: Component, diffusionModel?: ComponentWithLoras, llm?: ComponentWithLoras, vae?: Component}
 * @phpstan-type MinimaxH3VideoGenerateResult Result<array{video: Video}>
 * @phpstan-type MinimaxH3VideoGenerateVideoFramesResult Result<array{frames: Images, video: Video}>
 * @phpstan-type MinimaxH3VideoGenerateFramesResult Result<array{frames: Images}>
 * @phpstan-type MinimaxH3VideoGenerateFrameResult Result<array{image: Image}>
 * @phpstan-type MinimaxH3VideoGenerateAudioResult Result<array{audio: Audio}>
 * @phpstan-type MinimaxH3BaseVideoGenerateInputs array{cfgScale?: float|int, duration?: float|int, eta?: float|int, fps?: int, height: int, images?: list<Media>, length?: int, prompt: string, sampler?: 'euler'|'euler_a'|'heun'|'dpm2'|'dpm++2s_a'|'dpm++2m'|'dpm++2mv2'|'ipndm'|'ipndm_v'|'lcm'|'ddim_trailing'|'tcd'|'res_multistep'|'res_2s'|'er_sde'|'euler_cfg_pp'|'euler_ge'|'lms', scheduler?: 'discrete'|'karras'|'exponential'|'sgm_uniform'|'simple'|'smoothstep'|'kl_optimal'|'lcm'|'bong_tangent'|'ltx2'|'logit_normal'|'flux2'|'flux'|'beta'|'llada_image', seed?: int, shift?: float|int, steps?: int, width: int}
 * @phpstan-type MinimaxH3BaseVideoGenerateFormats array{audio?: never, frame?: never, frames?: list<int>, image?: never, images?: never, video?: 'webm'}|array{audio?: never, frame?: never, frames?: never, image?: never, images: 'png', video?: never}|array{audio?: never, frame: int, frames?: never, image: 'png', images?: never, video?: never}|array{audio: 'wav'|'ogg', frame?: never, frames?: never, image?: never, images?: never, video?: never}
 * @phpstan-type MinimaxH3BaseVideoGenerateComponents array{audioVae?: Component, diffusionModel?: ComponentWithLoras, llm?: ComponentWithLoras, vae?: Component}
 * @phpstan-type MinimaxH3BaseVideoGenerateResult Result<array{video: Video}>
 * @phpstan-type MinimaxH3BaseVideoGenerateVideoFramesResult Result<array{frames: Images, video: Video}>
 * @phpstan-type MinimaxH3BaseVideoGenerateFramesResult Result<array{frames: Images}>
 * @phpstan-type MinimaxH3BaseVideoGenerateFrameResult Result<array{image: Image}>
 * @phpstan-type MinimaxH3BaseVideoGenerateAudioResult Result<array{audio: Audio}>
 * @phpstan-type MinimaxH3Ref2vaVideoGenerateInputs array{audios?: list<Media>, cfgScale?: float|int, duration?: float|int, eta?: float|int, fps?: int, guideAudios?: list<GuideMedia>, guideImages?: list<GuideMedia>, height: int, images?: list<Media>, length?: int, prompt: string, refImageSize?: 'match'|'max', sampler?: 'euler'|'euler_a'|'heun'|'dpm2'|'dpm++2s_a'|'dpm++2m'|'dpm++2mv2'|'ipndm'|'ipndm_v'|'lcm'|'ddim_trailing'|'tcd'|'res_multistep'|'res_2s'|'er_sde'|'euler_cfg_pp'|'euler_ge'|'lms', scheduler?: 'discrete'|'karras'|'exponential'|'sgm_uniform'|'simple'|'smoothstep'|'kl_optimal'|'lcm'|'bong_tangent'|'ltx2'|'logit_normal'|'flux2'|'flux'|'beta'|'llada_image', seed?: int, shift?: float|int, steps?: int, videos?: list<VideoInput>, width: int}
 * @phpstan-type MinimaxH3Ref2vaVideoGenerateFormats array{audio?: never, frame?: never, frames?: list<int>, image?: never, images?: never, video?: 'webm'}|array{audio?: never, frame?: never, frames?: never, image?: never, images: 'png', video?: never}|array{audio?: never, frame: int, frames?: never, image: 'png', images?: never, video?: never}|array{audio: 'wav'|'ogg', frame?: never, frames?: never, image?: never, images?: never, video?: never}
 * @phpstan-type MinimaxH3Ref2vaVideoGenerateComponents array{audioVae?: Component, diffusionModel?: ComponentWithLoras, llm?: ComponentWithLoras, vae?: Component}
 * @phpstan-type MinimaxH3Ref2vaVideoGenerateResult Result<array{video: Video}>
 * @phpstan-type MinimaxH3Ref2vaVideoGenerateVideoFramesResult Result<array{frames: Images, video: Video}>
 * @phpstan-type MinimaxH3Ref2vaVideoGenerateFramesResult Result<array{frames: Images}>
 * @phpstan-type MinimaxH3Ref2vaVideoGenerateFrameResult Result<array{image: Image}>
 * @phpstan-type MinimaxH3Ref2vaVideoGenerateAudioResult Result<array{audio: Audio}>
 * @phpstan-type MinimaxH3Ref2vaBaseVideoGenerateInputs array{audios?: list<Media>, cfgScale?: float|int, duration?: float|int, eta?: float|int, fps?: int, guideAudios?: list<GuideMedia>, guideImages?: list<GuideMedia>, height: int, images?: list<Media>, length?: int, prompt: string, refImageSize?: 'match'|'max', sampler?: 'euler'|'euler_a'|'heun'|'dpm2'|'dpm++2s_a'|'dpm++2m'|'dpm++2mv2'|'ipndm'|'ipndm_v'|'lcm'|'ddim_trailing'|'tcd'|'res_multistep'|'res_2s'|'er_sde'|'euler_cfg_pp'|'euler_ge'|'lms', scheduler?: 'discrete'|'karras'|'exponential'|'sgm_uniform'|'simple'|'smoothstep'|'kl_optimal'|'lcm'|'bong_tangent'|'ltx2'|'logit_normal'|'flux2'|'flux'|'beta'|'llada_image', seed?: int, shift?: float|int, steps?: int, videos?: list<VideoInput>, width: int}
 * @phpstan-type MinimaxH3Ref2vaBaseVideoGenerateFormats array{audio?: never, frame?: never, frames?: list<int>, image?: never, images?: never, video?: 'webm'}|array{audio?: never, frame?: never, frames?: never, image?: never, images: 'png', video?: never}|array{audio?: never, frame: int, frames?: never, image: 'png', images?: never, video?: never}|array{audio: 'wav'|'ogg', frame?: never, frames?: never, image?: never, images?: never, video?: never}
 * @phpstan-type MinimaxH3Ref2vaBaseVideoGenerateComponents array{audioVae?: Component, diffusionModel?: ComponentWithLoras, llm?: ComponentWithLoras, vae?: Component}
 * @phpstan-type MinimaxH3Ref2vaBaseVideoGenerateResult Result<array{video: Video}>
 * @phpstan-type MinimaxH3Ref2vaBaseVideoGenerateVideoFramesResult Result<array{frames: Images, video: Video}>
 * @phpstan-type MinimaxH3Ref2vaBaseVideoGenerateFramesResult Result<array{frames: Images}>
 * @phpstan-type MinimaxH3Ref2vaBaseVideoGenerateFrameResult Result<array{image: Image}>
 * @phpstan-type MinimaxH3Ref2vaBaseVideoGenerateAudioResult Result<array{audio: Audio}>
 * @phpstan-type MinimaxH3ImageImageEditInputs array{cfgScale?: float|int, height: int, images: list<Media>, prompt: string, sampler?: 'euler', scheduler?: 'simple', seed?: int, steps?: int, width: int}
 * @phpstan-type MinimaxH3ImageImageEditFormats array{image?: 'png'}
 * @phpstan-type MinimaxH3ImageImageEditComponents array{diffusionModel?: ComponentWithLoras, llm?: Component, vae?: Component}
 * @phpstan-type MinimaxH3ImageImageEditResult Result<array{image: Image}>
 * @phpstan-type MinimaxMusic3AudioGenerateInputs array{arCfgScale?: float|int, cfgScale?: float|int, lyrics: string, maxDuration?: float|int, prompt: string, seed?: int, steps?: int, topK?: int}
 * @phpstan-type MinimaxMusic3AudioGenerateFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type MinimaxMusic3AudioGenerateComponents array{conditionEncoder?: Component, conditionEncoderConfig?: Component, config?: Component, languageModelConfig?: Component, model?: Component, rvqDepthDecoder?: Component, rvqDepthDecoderConfig?: Component, tokenizer?: Component, tokenizerConfig?: Component, transformer?: Component, transformerConfig?: Component, vocoder?: Component, vocoderConfig?: Component}
 * @phpstan-type MinimaxMusic3AudioGenerateResult Result<array{audio: Audio}>
 * @phpstan-type Moge2ImageGeometryInputs array{images: list<Media>, tokens?: int}
 * @phpstan-type Moge2ImageGeometryFormats array{raster?: 'f32'}
 * @phpstan-type Moge2ImageGeometryComponents array{model?: Component}
 * @phpstan-type Moge2ImageGeometryResult Result<array{depth: Raster, intrinsics: Intrinsics, mask: Image, normal: Raster, points: Raster}>
 * @phpstan-type Moge3ImageGeometryInputs array{images: list<Media>, refineSteps?: int, tokens?: int}
 * @phpstan-type Moge3ImageGeometryFormats array{raster?: 'f32'}
 * @phpstan-type Moge3ImageGeometryComponents array{model?: Component}
 * @phpstan-type Moge3ImageGeometryResult Result<array{depth: Raster, intrinsics: Intrinsics, mask: Image, normal: Raster, points: Raster}>
 * @phpstan-type MossImageImageGenerateInputs array{cfgScale?: float|int, eta?: float|int, height: int, negativePrompt?: string, prompt: string, sampler?: 'euler'|'euler_a'|'heun'|'dpm2'|'dpm++2s_a'|'dpm++2m'|'dpm++2mv2'|'ipndm'|'ipndm_v'|'lcm'|'ddim_trailing'|'tcd'|'res_multistep'|'res_2s'|'er_sde'|'euler_cfg_pp'|'euler_ge'|'lms', scheduler?: 'discrete'|'karras'|'exponential'|'sgm_uniform'|'simple'|'smoothstep'|'kl_optimal'|'lcm'|'bong_tangent'|'ltx2'|'logit_normal'|'flux2'|'flux'|'beta'|'llada_image', seed?: int, shift?: float|int, steps?: int, width: int}
 * @phpstan-type MossImageImageGenerateFormats array{image?: 'png'}
 * @phpstan-type MossImageImageGenerateComponents array{diffusionModel?: ComponentWithLoras, llm?: Component, tokenizer?: Component, vae?: Component}
 * @phpstan-type MossImageImageGenerateResult Result<array{image: Image}>
 * @phpstan-type MossSoundeffectAudioGenerateInputs array{cfgScale?: float|int, duration?: float|int, negativePrompt?: string, prompt: string, seed?: int, shift?: float|int, steps?: int}
 * @phpstan-type MossSoundeffectAudioGenerateFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type MossSoundeffectAudioGenerateComponents array{model?: Component}
 * @phpstan-type MossSoundeffectAudioGenerateResult Result<array{audio: Audio}>
 * @phpstan-type MossTranscribeDiarizeAudioTranscribeInputs array{audios: list<Media>, maxTokens?: int}
 * @phpstan-type MossTranscribeDiarizeAudioTranscribeFormats array{transcript?: 'json'}
 * @phpstan-type MossTranscribeDiarizeAudioTranscribeComponents array{model?: Component}
 * @phpstan-type MossTranscribeDiarizeAudioTranscribeResult Result<array{transcript: Transcript}>
 * @phpstan-type NafnetImageEnhanceInputs array{images: list<Media>}
 * @phpstan-type NafnetImageEnhanceFormats array{image?: 'png'}
 * @phpstan-type NafnetImageEnhanceComponents array{model?: Component}
 * @phpstan-type NafnetImageEnhanceResult Result<array{image: Image}>
 * @phpstan-type NafnetDeblurImageEnhanceInputs array{images: list<Media>}
 * @phpstan-type NafnetDeblurImageEnhanceFormats array{image?: 'png'}
 * @phpstan-type NafnetDeblurImageEnhanceComponents array{model?: Component}
 * @phpstan-type NafnetDeblurImageEnhanceResult Result<array{image: Image}>
 * @phpstan-type Qwen3AsrAudioTranscribeInputs array{audios: list<Media>, language?: 'ar'|'cs'|'da'|'de'|'el'|'en'|'es'|'fa'|'fi'|'fil'|'fr'|'hi'|'hu'|'id'|'it'|'ja'|'ko'|'mk'|'ms'|'nl'|'pl'|'pt'|'ro'|'ru'|'sv'|'th'|'tr'|'vi'|'yue'|'zh', maxTokens?: int, timestamps?: bool}
 * @phpstan-type Qwen3AsrAudioTranscribeFormats array{transcript?: 'json'}
 * @phpstan-type Qwen3AsrAudioTranscribeComponents array{aligner?: Component, model?: Component}
 * @phpstan-type Qwen3AsrAudioTranscribeResult Result<array{transcript: Transcript}>
 * @phpstan-type Qwen3TtsAudioSpeechInputs array{language?: 'auto'|'zh'|'en'|'ja'|'ko'|'de'|'fr'|'ru'|'pt'|'es'|'it', maxTokens?: int, prompt: string, references: list<VoiceReference>, repetitionPenalty?: float|int, seed?: int, subtalkerTemperature?: float|int, subtalkerTopK?: int, subtalkerTopP?: float|int, temperature?: float|int, topK?: int, topP?: float|int}
 * @phpstan-type Qwen3TtsAudioSpeechFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type Qwen3TtsAudioSpeechComponents array{asr?: Component, model?: Component}
 * @phpstan-type Qwen3TtsAudioSpeechResult Result<array{audio: Audio}>
 * @phpstan-type Qwen3TtsVoicedesignAudioSpeechInputs array{instruct: string, language?: 'auto'|'zh'|'en'|'ja'|'ko'|'de'|'fr'|'ru'|'pt'|'es'|'it', maxTokens?: int, prompt: string, repetitionPenalty?: float|int, seed?: int, subtalkerTemperature?: float|int, subtalkerTopK?: int, subtalkerTopP?: float|int, temperature?: float|int, topK?: int, topP?: float|int}
 * @phpstan-type Qwen3TtsVoicedesignAudioSpeechFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type Qwen3TtsVoicedesignAudioSpeechComponents array{model?: Component}
 * @phpstan-type Qwen3TtsVoicedesignAudioSpeechResult Result<array{audio: Audio}>
 * @phpstan-type QwenImage21ImageEditInputs array{alpha?: bool, cfgScale?: float|int, eta?: float|int, height: int, images: list<Media>, negativePrompt?: string, prompt: string, sampler?: 'euler'|'euler_a'|'heun'|'dpm2'|'dpm++2s_a'|'dpm++2m'|'dpm++2mv2'|'ipndm'|'ipndm_v'|'lcm'|'ddim_trailing'|'tcd'|'res_multistep'|'res_2s'|'er_sde'|'euler_cfg_pp'|'euler_ge'|'lms', scheduler?: 'discrete'|'karras'|'exponential'|'sgm_uniform'|'simple'|'smoothstep'|'kl_optimal'|'lcm'|'bong_tangent'|'ltx2'|'logit_normal'|'flux2'|'flux'|'beta'|'llada_image', seed?: int, shift?: float|int, steps?: int, width: int}
 * @phpstan-type QwenImage21ImageEditFormats array{image?: 'png'}
 * @phpstan-type QwenImage21ImageEditComponents array{diffusionModel?: ComponentWithLoras, llm?: Component, vae?: Component}
 * @phpstan-type QwenImage21ImageEditResult Result<array{image: Image}>
 * @phpstan-type QwenImage21ImageGenerateInputs array{alpha?: bool, cfgScale?: float|int, eta?: float|int, height: int, negativePrompt?: string, prompt: string, sampler?: 'euler'|'euler_a'|'heun'|'dpm2'|'dpm++2s_a'|'dpm++2m'|'dpm++2mv2'|'ipndm'|'ipndm_v'|'lcm'|'ddim_trailing'|'tcd'|'res_multistep'|'res_2s'|'er_sde'|'euler_cfg_pp'|'euler_ge'|'lms', scheduler?: 'discrete'|'karras'|'exponential'|'sgm_uniform'|'simple'|'smoothstep'|'kl_optimal'|'lcm'|'bong_tangent'|'ltx2'|'logit_normal'|'flux2'|'flux'|'beta'|'llada_image', seed?: int, shift?: float|int, steps?: int, width: int}
 * @phpstan-type QwenImage21ImageGenerateFormats array{image?: 'png'}
 * @phpstan-type QwenImage21ImageGenerateComponents array{diffusionModel?: ComponentWithLoras, llm?: Component, vae?: Component}
 * @phpstan-type QwenImage21ImageGenerateResult Result<array{image: Image}>
 * @phpstan-type RealCuganImageUpscaleInputs array{images: list<Media>}
 * @phpstan-type RealCuganImageUpscaleFormats array{image?: 'png'}
 * @phpstan-type RealCuganImageUpscaleComponents array{model?: Component}
 * @phpstan-type RealCuganImageUpscaleResult Result<array{image: Image}>
 * @phpstan-type RealesrganImageUpscaleInputs array{images: list<Media>}
 * @phpstan-type RealesrganImageUpscaleFormats array{image?: 'png'}
 * @phpstan-type RealesrganImageUpscaleComponents array{model?: Component}
 * @phpstan-type RealesrganImageUpscaleResult Result<array{image: Image}>
 * @phpstan-type RealesrganAnimevideov3ImageUpscaleInputs array{images: list<Media>}
 * @phpstan-type RealesrganAnimevideov3ImageUpscaleFormats array{image?: 'png'}
 * @phpstan-type RealesrganAnimevideov3ImageUpscaleComponents array{model?: Component}
 * @phpstan-type RealesrganAnimevideov3ImageUpscaleResult Result<array{image: Image}>
 * @phpstan-type RelayVsrVideoUpscaleInputs array{scale?: int, seed?: int, videos: list<VideoInput>, windowSize?: int}
 * @phpstan-type RelayVsrVideoUpscaleFormats array{audio?: never, frame?: never, frames?: list<int>, image?: never, images?: never, video?: 'webm'}|array{audio?: never, frame?: never, frames?: never, image?: never, images: 'png', video?: never}|array{audio?: never, frame: int, frames?: never, image: 'png', images?: never, video?: never}|array{audio: 'wav'|'ogg', frame?: never, frames?: never, image?: never, images?: never, video?: never}
 * @phpstan-type RelayVsrVideoUpscaleComponents array{diffusionModel?: Component, vae?: Component}
 * @phpstan-type RelayVsrVideoUpscaleResult Result<array{video: Video}>
 * @phpstan-type RelayVsrVideoUpscaleVideoFramesResult Result<array{frames: Images, video: Video}>
 * @phpstan-type RelayVsrVideoUpscaleFramesResult Result<array{frames: Images}>
 * @phpstan-type RelayVsrVideoUpscaleFrameResult Result<array{image: Image}>
 * @phpstan-type RelayVsrVideoUpscaleAudioResult Result<array{audio?: Audio}>
 * @phpstan-type RfDetrImageDetectInputs array{images: list<Media>, scoreThreshold?: float|int}
 * @phpstan-type RfDetrImageDetectFormats array{detections?: 'json'}
 * @phpstan-type RfDetrImageDetectComponents array{model?: Component}
 * @phpstan-type RfDetrImageDetectResult Result<array{detections: Detections}>
 * @phpstan-type RfDetrVideoTrackInputs array{cuts?: list<int>, maxLostFrames?: int, scoreThreshold?: float|int, videos: list<VideoInput>}
 * @phpstan-type RfDetrVideoTrackFormats array{tracks?: 'json'}
 * @phpstan-type RfDetrVideoTrackComponents array{model?: Component}
 * @phpstan-type RfDetrVideoTrackResult Result<array{tracks: Tracks}>
 * @phpstan-type RifeVideoInterpolateInputs array{cuts?: list<int>, videos: list<VideoInput>}
 * @phpstan-type RifeVideoInterpolateFormats array{audio?: never, frame?: never, frames?: list<int>, image?: never, images?: never, video?: 'webm'}|array{audio?: never, frame?: never, frames?: never, image?: never, images: 'png', video?: never}|array{audio?: never, frame: int, frames?: never, image: 'png', images?: never, video?: never}|array{audio: 'wav'|'ogg', frame?: never, frames?: never, image?: never, images?: never, video?: never}
 * @phpstan-type RifeVideoInterpolateComponents array{model?: Component}
 * @phpstan-type RifeVideoInterpolateResult Result<array{video: Video}>
 * @phpstan-type RifeVideoInterpolateVideoFramesResult Result<array{frames: Images, video: Video}>
 * @phpstan-type RifeVideoInterpolateFramesResult Result<array{frames: Images}>
 * @phpstan-type RifeVideoInterpolateFrameResult Result<array{image: Image}>
 * @phpstan-type RifeVideoInterpolateAudioResult Result<array{audio?: Audio}>
 * @phpstan-type RtmwImagePoseInputs array{boxes?: list<Box>, drawBody?: bool, drawFace?: bool, drawHands?: bool, images: list<Media>, scoreThreshold?: float|int}
 * @phpstan-type RtmwImagePoseFormats array{poses?: 'json'}
 * @phpstan-type RtmwImagePoseComponents array{model?: Component}
 * @phpstan-type RtmwImagePoseResult Result<array{image: Image, poses: Poses}>
 * @phpstan-type SamImageSegmentInputs array{box?: Box, images: list<Media>, points?: list<Point>}
 * @phpstan-type SamImageSegmentFormats array{image?: 'png'}
 * @phpstan-type SamImageSegmentComponents array{model?: Component}
 * @phpstan-type SamImageSegmentResult Result<array{mask: Image}>
 * @phpstan-type Sam21ImageSegmentInputs array{box?: Box, images: list<Media>, points?: list<Point>}
 * @phpstan-type Sam21ImageSegmentFormats array{image?: 'png'}
 * @phpstan-type Sam21ImageSegmentComponents array{model?: Component}
 * @phpstan-type Sam21ImageSegmentResult Result<array{mask: Image}>
 * @phpstan-type Sam21VideoSegmentInputs array{box?: Box, points?: list<Point>, videos: list<VideoInput>}
 * @phpstan-type Sam21VideoSegmentFormats array{frame?: never, frames?: list<int>, image?: never, images?: never, video?: 'webm'}|array{frame?: never, frames?: never, image?: never, images: 'png', video?: never}|array{frame: int, frames?: never, image: 'png', images?: never, video?: never}
 * @phpstan-type Sam21VideoSegmentComponents array{model?: Component}
 * @phpstan-type Sam21VideoSegmentResult Result<array{video: Video}>
 * @phpstan-type Sam21VideoSegmentVideoFramesResult Result<array{frames: Images, video: Video}>
 * @phpstan-type Sam21VideoSegmentFramesResult Result<array{frames: Images}>
 * @phpstan-type Sam21VideoSegmentFrameResult Result<array{image: Image}>
 * @phpstan-type Sam3ImageSegmentInputs array{images: list<Media>, prompt: string, scoreThreshold?: float|int}
 * @phpstan-type Sam3ImageSegmentFormats array{detections?: 'json'}
 * @phpstan-type Sam3ImageSegmentComponents array{model?: Component}
 * @phpstan-type Sam3ImageSegmentResult Result<array{detections: Detections, masks?: Images}>
 * @phpstan-type Sam31ImageSegmentInputs array{images: list<Media>, prompt: string, scoreThreshold?: float|int}
 * @phpstan-type Sam31ImageSegmentFormats array{detections?: 'json'}
 * @phpstan-type Sam31ImageSegmentComponents array{model?: Component}
 * @phpstan-type Sam31ImageSegmentResult Result<array{detections: Detections, masks?: Images}>
 * @phpstan-type Sam31VideoSegmentInputs array{memoryHistory?: int, pointerHistory?: int, prompt: string, scoreThreshold?: float|int, videos: list<VideoInput>}
 * @phpstan-type Sam31VideoSegmentFormats array{frame?: never, frames?: list<int>, image?: never, images?: never, video?: 'webm'}|array{frame?: never, frames?: never, image?: never, images: 'png', video?: never}|array{frame: int, frames?: never, image: 'png', images?: never, video?: never}
 * @phpstan-type Sam31VideoSegmentComponents array{model?: Component}
 * @phpstan-type Sam31VideoSegmentResult Result<array{tracks: Tracks, video: Video}>
 * @phpstan-type Sam31VideoSegmentVideoFramesResult Result<array{frames: Images, tracks: Tracks, video: Video}>
 * @phpstan-type Sam31VideoSegmentFramesResult Result<array{frames: Images, tracks: Tracks}>
 * @phpstan-type Sam31VideoSegmentFrameResult Result<array{image: Image, tracks: Tracks}>
 * @phpstan-type Seedvr2VideoUpscaleInputs array{resolution?: int, seed?: int, temporalChunkSize?: int, videos: list<VideoInput>}
 * @phpstan-type Seedvr2VideoUpscaleFormats array{audio?: never, frame?: never, frames?: list<int>, image?: never, images?: never, video?: 'webm'}|array{audio?: never, frame?: never, frames?: never, image?: never, images: 'png', video?: never}|array{audio?: never, frame: int, frames?: never, image: 'png', images?: never, video?: never}|array{audio: 'wav'|'ogg', frame?: never, frames?: never, image?: never, images?: never, video?: never}
 * @phpstan-type Seedvr2VideoUpscaleComponents array{diffusionModel?: Component, vae?: Component}
 * @phpstan-type Seedvr2VideoUpscaleResult Result<array{video: Video}>
 * @phpstan-type Seedvr2VideoUpscaleVideoFramesResult Result<array{frames: Images, video: Video}>
 * @phpstan-type Seedvr2VideoUpscaleFramesResult Result<array{frames: Images}>
 * @phpstan-type Seedvr2VideoUpscaleFrameResult Result<array{image: Image}>
 * @phpstan-type Seedvr2VideoUpscaleAudioResult Result<array{audio?: Audio}>
 * @phpstan-type SidonAudioEnhanceInputs array{audios: list<Media>}
 * @phpstan-type SidonAudioEnhanceFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type SidonAudioEnhanceComponents array{model?: Component}
 * @phpstan-type SidonAudioEnhanceResult Result<array{audio: Audio}>
 * @phpstan-type Siglip2ImageEmbedInputs array{images: list<Media>}
 * @phpstan-type Siglip2ImageEmbedFormats array{embedding?: 'json'}
 * @phpstan-type Siglip2ImageEmbedComponents array{model?: Component}
 * @phpstan-type Siglip2ImageEmbedResult Result<array{embedding: Embedding}>
 * @phpstan-type Siglip2TextEmbedInputs array{prompt: string}
 * @phpstan-type Siglip2TextEmbedFormats array{embedding?: 'json'}
 * @phpstan-type Siglip2TextEmbedComponents array{model?: Component}
 * @phpstan-type Siglip2TextEmbedResult Result<array{embedding: Embedding}>
 * @phpstan-type StableAudioAudioGenerateInputs array{apgScale?: float|int, cfgScale?: float|int, duration?: float|int, negativePrompt?: string, prompt: string, sampler?: 'pingpong'|'euler', seed?: int, steps?: int}
 * @phpstan-type StableAudioAudioGenerateFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type StableAudioAudioGenerateComponents array{model?: Component}
 * @phpstan-type StableAudioAudioGenerateResult Result<array{audio: Audio}>
 * @phpstan-type Transnet2VideoShotsInputs array{scoreThreshold?: float|int, videos: list<VideoInput>}
 * @phpstan-type Transnet2VideoShotsFormats array{shots?: 'json'}
 * @phpstan-type Transnet2VideoShotsComponents array{model?: Component}
 * @phpstan-type Transnet2VideoShotsResult Result<array{shots: Shots}>
 * @phpstan-type VideoDepthAnythingVideoGeometryInputs array{inputSize?: int, videos: list<VideoInput>}
 * @phpstan-type VideoDepthAnythingVideoGeometryFormats array{frame?: never, frames?: list<int>, image?: never, images?: never, raster?: never, video?: 'webm'}|array{frame?: never, frames?: never, image?: never, images: 'png', raster?: never, video?: never}|array{frame: int, frames?: never, image: 'png', images?: never, raster?: never, video?: never}|array{frame?: never, frames?: never, image?: never, images?: never, raster: 'f32', video?: never}
 * @phpstan-type VideoDepthAnythingVideoGeometryComponents array{model?: Component}
 * @phpstan-type VideoDepthAnythingVideoGeometryResult Result<array{video: Video}>
 * @phpstan-type VideoDepthAnythingVideoGeometryVideoFramesResult Result<array{frames: Images, video: Video}>
 * @phpstan-type VideoDepthAnythingVideoGeometryFramesResult Result<array{frames: Images}>
 * @phpstan-type VideoDepthAnythingVideoGeometryFrameResult Result<array{image: Image}>
 * @phpstan-type VideoDepthAnythingVideoGeometryRasterResult Result<array{depth: Raster}>
 * @phpstan-type VideoDepthAnythingMetricVideoGeometryInputs array{inputSize?: int, videos: list<VideoInput>}
 * @phpstan-type VideoDepthAnythingMetricVideoGeometryFormats array{frame?: never, frames?: list<int>, image?: never, images?: never, raster?: never, video?: 'webm'}|array{frame?: never, frames?: never, image?: never, images: 'png', raster?: never, video?: never}|array{frame: int, frames?: never, image: 'png', images?: never, raster?: never, video?: never}|array{frame?: never, frames?: never, image?: never, images?: never, raster: 'f32', video?: never}
 * @phpstan-type VideoDepthAnythingMetricVideoGeometryComponents array{model?: Component}
 * @phpstan-type VideoDepthAnythingMetricVideoGeometryResult Result<array{video: Video}>
 * @phpstan-type VideoDepthAnythingMetricVideoGeometryVideoFramesResult Result<array{frames: Images, video: Video}>
 * @phpstan-type VideoDepthAnythingMetricVideoGeometryFramesResult Result<array{frames: Images}>
 * @phpstan-type VideoDepthAnythingMetricVideoGeometryFrameResult Result<array{image: Image}>
 * @phpstan-type VideoDepthAnythingMetricVideoGeometryRasterResult Result<array{depth: Raster}>
 * @phpstan-type VideomaeVideoClassifyInputs array{videos: list<VideoInput>}
 * @phpstan-type VideomaeVideoClassifyFormats array{classes?: 'json'}
 * @phpstan-type VideomaeVideoClassifyComponents array{model?: Component}
 * @phpstan-type VideomaeVideoClassifyResult Result<array{classes: Classes}>
 * @phpstan-type VideoprismTextEmbedInputs array{prompt: string}
 * @phpstan-type VideoprismTextEmbedFormats array{embedding?: 'json'}
 * @phpstan-type VideoprismTextEmbedComponents array{model?: Component}
 * @phpstan-type VideoprismTextEmbedResult Result<array{embedding: Embedding}>
 * @phpstan-type VideoprismVideoEmbedInputs array{videos: list<VideoInput>}
 * @phpstan-type VideoprismVideoEmbedFormats array{embedding?: 'json'}
 * @phpstan-type VideoprismVideoEmbedComponents array{model?: Component}
 * @phpstan-type VideoprismVideoEmbedResult Result<array{embedding: Embedding}>
 * @phpstan-type VitmatteImageMatteInputs array{images: list<Media>, inputSize?: int, masks: list<Media>, trimapRadius?: int}
 * @phpstan-type VitmatteImageMatteFormats array{image?: 'png'}
 * @phpstan-type VitmatteImageMatteComponents array{model?: Component}
 * @phpstan-type VitmatteImageMatteResult Result<array{image: Image, mask: Image}>
 * @phpstan-type VoiceIsolatorAudioEnhanceInputs array{audios: list<Media>}
 * @phpstan-type VoiceIsolatorAudioEnhanceFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type VoiceIsolatorAudioEnhanceComponents array{model?: Component}
 * @phpstan-type VoiceIsolatorAudioEnhanceResult Result<array{audio: Audio}>
 * @phpstan-type Voxcpm2AudioSpeechInputs array{cfgScale?: float|int, instruct?: string, maxTokens?: int, prompt: string, references?: list<VoiceReference>, seed?: int, steps?: int}
 * @phpstan-type Voxcpm2AudioSpeechFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type Voxcpm2AudioSpeechComponents array{model?: Component}
 * @phpstan-type Voxcpm2AudioSpeechResult Result<array{audio: Audio}>
 * @phpstan-type Yue2AudioGenerateInputs array{abcRepetitionPenalty?: float|int, abcTemperature?: float|int, abcTopK?: int, abcTopP?: float|int, bpm?: int, cfgScale?: float|int, lyrics: string, lyricsCfgScale?: float|int, maxDuration?: float|int, mode?: 'full'|'melody', prompt: string, seed?: int, semanticRepetitionPenalty?: float|int, semanticTemperature?: float|int, semanticTopK?: int, semanticTopP?: float|int, steps?: int}
 * @phpstan-type Yue2AudioGenerateFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type Yue2AudioGenerateComponents array{generationConfig?: Component, model?: Component, modelConfig?: Component, tokenizer?: Component, vae?: Component, vaeConfig?: Component}
 * @phpstan-type Yue2AudioGenerateResult Result<array{audio: Audio}>
 * @phpstan-type YunetImageDetectInputs array{images: list<Media>, scoreThreshold?: float|int}
 * @phpstan-type YunetImageDetectFormats array{faces?: 'json'}
 * @phpstan-type YunetImageDetectComponents array{model?: Component}
 * @phpstan-type YunetImageDetectResult Result<array{faces: Faces}>
 * @phpstan-type ZImageImageGenerateInputs array{cfgScale?: float|int, eta?: float|int, height: int, prompt: string, sampler?: 'euler'|'euler_a'|'heun'|'dpm2'|'dpm++2s_a'|'dpm++2m'|'dpm++2mv2'|'ipndm'|'ipndm_v'|'lcm'|'ddim_trailing'|'tcd'|'res_multistep'|'res_2s'|'er_sde'|'euler_cfg_pp'|'euler_ge'|'lms', scheduler?: 'discrete'|'karras'|'exponential'|'sgm_uniform'|'simple'|'smoothstep'|'kl_optimal'|'lcm'|'bong_tangent'|'ltx2'|'logit_normal'|'flux2'|'flux'|'beta'|'llada_image', seed?: int, shift?: float|int, steps?: int, width: int}
 * @phpstan-type ZImageImageGenerateFormats array{image?: 'png'}
 * @phpstan-type ZImageImageGenerateComponents array{diffusionModel?: ComponentWithLoras, llm?: Component, vae?: Component}
 * @phpstan-type ZImageImageGenerateResult Result<array{image: Image}>
 * @phpstan-type Zonos2AudioSpeechInputs array{accurateMode?: bool, cleanSpeakerBackground?: bool, maxTokens?: int, minP?: float|int, prompt: string, references: list<VoiceReference>, repetitionCodebooks?: int, repetitionPenalty?: float|int, repetitionWindow?: int, seed?: int, speakingRateBucket?: int, temperature?: float|int, topK?: int, topP?: float|int}
 * @phpstan-type Zonos2AudioSpeechFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type Zonos2AudioSpeechComponents array{dac?: Component, model?: Component, speakerEncoder?: Component}
 * @phpstan-type Zonos2AudioSpeechResult Result<array{audio: Audio}>
 * @phpstan-type Zonos3AudioSpeechInputs array{cfgScale?: float|int, fmax?: float|int, language?: 'en_us'|'en_gb'|'fr_fr'|'de'|'es'|'it'|'pt_br'|'ja'|'cmn'|'ko', loudness?: float|int, maxTokens?: int, minP?: float|int, prompt: string, references?: list<VoiceReference>, repetitionCodebooks?: int, repetitionPenalty?: float|int, repetitionWindow?: int, seed?: int, speakingRate?: float|int, temperature?: float|int, topK?: int, topP?: float|int}
 * @phpstan-type Zonos3AudioSpeechFormats array{audio?: 'wav'|'ogg'}
 * @phpstan-type Zonos3AudioSpeechComponents array{decoder?: Component, model?: Component, speakerEncoder?: Component}
 * @phpstan-type Zonos3AudioSpeechResult Result<array{audio: Audio}>
 * @phpstan-type KindMap array{
 *     'ace_step/audio.generate': array{inputs: AceStepAudioGenerateInputs, formats: AceStepAudioGenerateFormats, components: AceStepAudioGenerateComponents, result: AceStepAudioGenerateResult, framesResult: AceStepAudioGenerateResult, imagesResult: AceStepAudioGenerateResult, imageResult: AceStepAudioGenerateResult, audioResult: AceStepAudioGenerateResult, rasterResult: AceStepAudioGenerateResult},
 *     'anima/image.generate': array{inputs: AnimaImageGenerateInputs, formats: AnimaImageGenerateFormats, components: AnimaImageGenerateComponents, result: AnimaImageGenerateResult, framesResult: AnimaImageGenerateResult, imagesResult: AnimaImageGenerateResult, imageResult: AnimaImageGenerateResult, audioResult: AnimaImageGenerateResult, rasterResult: AnimaImageGenerateResult},
 *     'anyline/image.lineart': array{inputs: AnylineImageLineartInputs, formats: AnylineImageLineartFormats, components: AnylineImageLineartComponents, result: AnylineImageLineartResult, framesResult: AnylineImageLineartResult, imagesResult: AnylineImageLineartResult, imageResult: AnylineImageLineartResult, audioResult: AnylineImageLineartResult, rasterResult: AnylineImageLineartResult},
 *     'beat_this/audio.beats': array{inputs: BeatThisAudioBeatsInputs, formats: BeatThisAudioBeatsFormats, components: BeatThisAudioBeatsComponents, result: BeatThisAudioBeatsResult, framesResult: BeatThisAudioBeatsResult, imagesResult: BeatThisAudioBeatsResult, imageResult: BeatThisAudioBeatsResult, audioResult: BeatThisAudioBeatsResult, rasterResult: BeatThisAudioBeatsResult},
 *     'ben2/image.matte': array{inputs: Ben2ImageMatteInputs, formats: Ben2ImageMatteFormats, components: Ben2ImageMatteComponents, result: Ben2ImageMatteResult, framesResult: Ben2ImageMatteResult, imagesResult: Ben2ImageMatteResult, imageResult: Ben2ImageMatteResult, audioResult: Ben2ImageMatteResult, rasterResult: Ben2ImageMatteResult},
 *     'birefnet/image.matte': array{inputs: BirefnetImageMatteInputs, formats: BirefnetImageMatteFormats, components: BirefnetImageMatteComponents, result: BirefnetImageMatteResult, framesResult: BirefnetImageMatteResult, imagesResult: BirefnetImageMatteResult, imageResult: BirefnetImageMatteResult, audioResult: BirefnetImageMatteResult, rasterResult: BirefnetImageMatteResult},
 *     'birefnet:matting/image.matte': array{inputs: BirefnetMattingImageMatteInputs, formats: BirefnetMattingImageMatteFormats, components: BirefnetMattingImageMatteComponents, result: BirefnetMattingImageMatteResult, framesResult: BirefnetMattingImageMatteResult, imagesResult: BirefnetMattingImageMatteResult, imageResult: BirefnetMattingImageMatteResult, audioResult: BirefnetMattingImageMatteResult, rasterResult: BirefnetMattingImageMatteResult},
 *     'bs_roformer/audio.separate': array{inputs: BsRoformerAudioSeparateInputs, formats: BsRoformerAudioSeparateFormats, components: BsRoformerAudioSeparateComponents, result: BsRoformerAudioSeparateResult, framesResult: BsRoformerAudioSeparateResult, imagesResult: BsRoformerAudioSeparateResult, imageResult: BsRoformerAudioSeparateResult, audioResult: BsRoformerAudioSeparateResult, rasterResult: BsRoformerAudioSeparateResult},
 *     'chatterbox/audio.revoice': array{inputs: ChatterboxAudioRevoiceInputs, formats: ChatterboxAudioRevoiceFormats, components: ChatterboxAudioRevoiceComponents, result: ChatterboxAudioRevoiceResult, framesResult: ChatterboxAudioRevoiceResult, imagesResult: ChatterboxAudioRevoiceResult, imageResult: ChatterboxAudioRevoiceResult, audioResult: ChatterboxAudioRevoiceResult, rasterResult: ChatterboxAudioRevoiceResult},
 *     'chatterbox/audio.speech': array{inputs: ChatterboxAudioSpeechInputs, formats: ChatterboxAudioSpeechFormats, components: ChatterboxAudioSpeechComponents, result: ChatterboxAudioSpeechResult, framesResult: ChatterboxAudioSpeechResult, imagesResult: ChatterboxAudioSpeechResult, imageResult: ChatterboxAudioSpeechResult, audioResult: ChatterboxAudioSpeechResult, rasterResult: ChatterboxAudioSpeechResult},
 *     'cohere_asr2/audio.transcribe': array{inputs: CohereAsr2AudioTranscribeInputs, formats: CohereAsr2AudioTranscribeFormats, components: CohereAsr2AudioTranscribeComponents, result: CohereAsr2AudioTranscribeResult, framesResult: CohereAsr2AudioTranscribeResult, imagesResult: CohereAsr2AudioTranscribeResult, imageResult: CohereAsr2AudioTranscribeResult, audioResult: CohereAsr2AudioTranscribeResult, rasterResult: CohereAsr2AudioTranscribeResult},
 *     'cosyvoice3/audio.revoice': array{inputs: Cosyvoice3AudioRevoiceInputs, formats: Cosyvoice3AudioRevoiceFormats, components: Cosyvoice3AudioRevoiceComponents, result: Cosyvoice3AudioRevoiceResult, framesResult: Cosyvoice3AudioRevoiceResult, imagesResult: Cosyvoice3AudioRevoiceResult, imageResult: Cosyvoice3AudioRevoiceResult, audioResult: Cosyvoice3AudioRevoiceResult, rasterResult: Cosyvoice3AudioRevoiceResult},
 *     'cosyvoice3/audio.speech': array{inputs: Cosyvoice3AudioSpeechInputs, formats: Cosyvoice3AudioSpeechFormats, components: Cosyvoice3AudioSpeechComponents, result: Cosyvoice3AudioSpeechResult, framesResult: Cosyvoice3AudioSpeechResult, imagesResult: Cosyvoice3AudioSpeechResult, imageResult: Cosyvoice3AudioSpeechResult, audioResult: Cosyvoice3AudioSpeechResult, rasterResult: Cosyvoice3AudioSpeechResult},
 *     'cotracker3/video.track': array{inputs: Cotracker3VideoTrackInputs, formats: Cotracker3VideoTrackFormats, components: Cotracker3VideoTrackComponents, result: Cotracker3VideoTrackResult, framesResult: Cotracker3VideoTrackResult, imagesResult: Cotracker3VideoTrackResult, imageResult: Cotracker3VideoTrackResult, audioResult: Cotracker3VideoTrackResult, rasterResult: Cotracker3VideoTrackResult},
 *     'ddcolor/image.colorize': array{inputs: DdcolorImageColorizeInputs, formats: DdcolorImageColorizeFormats, components: DdcolorImageColorizeComponents, result: DdcolorImageColorizeResult, framesResult: DdcolorImageColorizeResult, imagesResult: DdcolorImageColorizeResult, imageResult: DdcolorImageColorizeResult, audioResult: DdcolorImageColorizeResult, rasterResult: DdcolorImageColorizeResult},
 *     'depth_anything3/image.geometry': array{inputs: DepthAnything3ImageGeometryInputs, formats: DepthAnything3ImageGeometryFormats, components: DepthAnything3ImageGeometryComponents, result: DepthAnything3ImageGeometryResult, framesResult: DepthAnything3ImageGeometryResult, imagesResult: DepthAnything3ImageGeometryResult, imageResult: DepthAnything3ImageGeometryResult, audioResult: DepthAnything3ImageGeometryResult, rasterResult: DepthAnything3ImageGeometryResult},
 *     'depth_anything3:video/video.geometry': array{inputs: DepthAnything3VideoVideoGeometryInputs, formats: DepthAnything3VideoVideoGeometryFormats, components: DepthAnything3VideoVideoGeometryComponents, result: DepthAnything3VideoVideoGeometryResult, framesResult: DepthAnything3VideoVideoGeometryResult, imagesResult: DepthAnything3VideoVideoGeometryResult, imageResult: DepthAnything3VideoVideoGeometryResult, audioResult: DepthAnything3VideoVideoGeometryResult, rasterResult: DepthAnything3VideoVideoGeometryResult},
 *     'dinov2/image.embed': array{inputs: Dinov2ImageEmbedInputs, formats: Dinov2ImageEmbedFormats, components: Dinov2ImageEmbedComponents, result: Dinov2ImageEmbedResult, framesResult: Dinov2ImageEmbedResult, imagesResult: Dinov2ImageEmbedResult, imageResult: Dinov2ImageEmbedResult, audioResult: Dinov2ImageEmbedResult, rasterResult: Dinov2ImageEmbedResult},
 *     'dwpose/image.pose': array{inputs: DwposeImagePoseInputs, formats: DwposeImagePoseFormats, components: DwposeImagePoseComponents, result: DwposeImagePoseResult, framesResult: DwposeImagePoseResult, imagesResult: DwposeImagePoseResult, imageResult: DwposeImagePoseResult, audioResult: DwposeImagePoseResult, rasterResult: DwposeImagePoseResult},
 *     'fgt/video.inpaint': array{inputs: FgtVideoInpaintInputs, formats: FgtVideoInpaintFormats, components: FgtVideoInpaintComponents, result: FgtVideoInpaintResult, framesResult: FgtVideoInpaintVideoFramesResult, imagesResult: FgtVideoInpaintFramesResult, imageResult: FgtVideoInpaintFrameResult, audioResult: FgtVideoInpaintAudioResult, rasterResult: FgtVideoInpaintResult},
 *     'fibo2/image.edit': array{inputs: Fibo2ImageEditInputs, formats: Fibo2ImageEditFormats, components: Fibo2ImageEditComponents, result: Fibo2ImageEditResult, framesResult: Fibo2ImageEditResult, imagesResult: Fibo2ImageEditResult, imageResult: Fibo2ImageEditResult, audioResult: Fibo2ImageEditResult, rasterResult: Fibo2ImageEditResult},
 *     'fibo2/image.generate': array{inputs: Fibo2ImageGenerateInputs, formats: Fibo2ImageGenerateFormats, components: Fibo2ImageGenerateComponents, result: Fibo2ImageGenerateResult, framesResult: Fibo2ImageGenerateResult, imagesResult: Fibo2ImageGenerateResult, imageResult: Fibo2ImageGenerateResult, audioResult: Fibo2ImageGenerateResult, rasterResult: Fibo2ImageGenerateResult},
 *     'fish_drama3/audio.speech': array{inputs: FishDrama3AudioSpeechInputs, formats: FishDrama3AudioSpeechFormats, components: FishDrama3AudioSpeechComponents, result: FishDrama3AudioSpeechResult, framesResult: FishDrama3AudioSpeechResult, imagesResult: FishDrama3AudioSpeechResult, imageResult: FishDrama3AudioSpeechResult, audioResult: FishDrama3AudioSpeechResult, rasterResult: FishDrama3AudioSpeechResult},
 *     'flux3/image.edit': array{inputs: Flux3ImageEditInputs, formats: Flux3ImageEditFormats, components: Flux3ImageEditComponents, result: Flux3ImageEditResult, framesResult: Flux3ImageEditResult, imagesResult: Flux3ImageEditResult, imageResult: Flux3ImageEditResult, audioResult: Flux3ImageEditResult, rasterResult: Flux3ImageEditResult},
 *     'flux3/image.generate': array{inputs: Flux3ImageGenerateInputs, formats: Flux3ImageGenerateFormats, components: Flux3ImageGenerateComponents, result: Flux3ImageGenerateResult, framesResult: Flux3ImageGenerateResult, imagesResult: Flux3ImageGenerateResult, imageResult: Flux3ImageGenerateResult, audioResult: Flux3ImageGenerateResult, rasterResult: Flux3ImageGenerateResult},
 *     'git/image.caption': array{inputs: GitImageCaptionInputs, formats: GitImageCaptionFormats, components: GitImageCaptionComponents, result: GitImageCaptionResult, framesResult: GitImageCaptionResult, imagesResult: GitImageCaptionResult, imageResult: GitImageCaptionResult, audioResult: GitImageCaptionResult, rasterResult: GitImageCaptionResult},
 *     'git:vatex/video.caption': array{inputs: GitVatexVideoCaptionInputs, formats: GitVatexVideoCaptionFormats, components: GitVatexVideoCaptionComponents, result: GitVatexVideoCaptionResult, framesResult: GitVatexVideoCaptionResult, imagesResult: GitVatexVideoCaptionResult, imageResult: GitVatexVideoCaptionResult, audioResult: GitVatexVideoCaptionResult, rasterResult: GitVatexVideoCaptionResult},
 *     'htdemucs/audio.separate': array{inputs: HtdemucsAudioSeparateInputs, formats: HtdemucsAudioSeparateFormats, components: HtdemucsAudioSeparateComponents, result: HtdemucsAudioSeparateResult, framesResult: HtdemucsAudioSeparateResult, imagesResult: HtdemucsAudioSeparateResult, imageResult: HtdemucsAudioSeparateResult, audioResult: HtdemucsAudioSeparateResult, rasterResult: HtdemucsAudioSeparateResult},
 *     'ideogram4/image.generate': array{inputs: Ideogram4ImageGenerateInputs, formats: Ideogram4ImageGenerateFormats, components: Ideogram4ImageGenerateComponents, result: Ideogram4ImageGenerateResult, framesResult: Ideogram4ImageGenerateResult, imagesResult: Ideogram4ImageGenerateResult, imageResult: Ideogram4ImageGenerateResult, audioResult: Ideogram4ImageGenerateResult, rasterResult: Ideogram4ImageGenerateResult},
 *     'irodori_tts/audio.speech': array{inputs: IrodoriTtsAudioSpeechInputs, formats: IrodoriTtsAudioSpeechFormats, components: IrodoriTtsAudioSpeechComponents, result: IrodoriTtsAudioSpeechResult, framesResult: IrodoriTtsAudioSpeechResult, imagesResult: IrodoriTtsAudioSpeechResult, imageResult: IrodoriTtsAudioSpeechResult, audioResult: IrodoriTtsAudioSpeechResult, rasterResult: IrodoriTtsAudioSpeechResult},
 *     'kandinsky_imagesr/image.upscale': array{inputs: KandinskyImagesrImageUpscaleInputs, formats: KandinskyImagesrImageUpscaleFormats, components: KandinskyImagesrImageUpscaleComponents, result: KandinskyImagesrImageUpscaleResult, framesResult: KandinskyImagesrImageUpscaleResult, imagesResult: KandinskyImagesrImageUpscaleResult, imageResult: KandinskyImagesrImageUpscaleResult, audioResult: KandinskyImagesrImageUpscaleResult, rasterResult: KandinskyImagesrImageUpscaleResult},
 *     'krea2/image.generate': array{inputs: Krea2ImageGenerateInputs, formats: Krea2ImageGenerateFormats, components: Krea2ImageGenerateComponents, result: Krea2ImageGenerateResult, framesResult: Krea2ImageGenerateResult, imagesResult: Krea2ImageGenerateResult, imageResult: Krea2ImageGenerateResult, audioResult: Krea2ImageGenerateResult, rasterResult: Krea2ImageGenerateResult},
 *     'lama/image.inpaint': array{inputs: LamaImageInpaintInputs, formats: LamaImageInpaintFormats, components: LamaImageInpaintComponents, result: LamaImageInpaintResult, framesResult: LamaImageInpaintResult, imagesResult: LamaImageInpaintResult, imageResult: LamaImageInpaintResult, audioResult: LamaImageInpaintResult, rasterResult: LamaImageInpaintResult},
 *     'ltx2/video.generate': array{inputs: Ltx2VideoGenerateInputs, formats: Ltx2VideoGenerateFormats, components: Ltx2VideoGenerateComponents, result: Ltx2VideoGenerateResult, framesResult: Ltx2VideoGenerateVideoFramesResult, imagesResult: Ltx2VideoGenerateFramesResult, imageResult: Ltx2VideoGenerateFrameResult, audioResult: Ltx2VideoGenerateAudioResult, rasterResult: Ltx2VideoGenerateResult},
 *     'ltx2:base/video.generate': array{inputs: Ltx2BaseVideoGenerateInputs, formats: Ltx2BaseVideoGenerateFormats, components: Ltx2BaseVideoGenerateComponents, result: Ltx2BaseVideoGenerateResult, framesResult: Ltx2BaseVideoGenerateVideoFramesResult, imagesResult: Ltx2BaseVideoGenerateFramesResult, imageResult: Ltx2BaseVideoGenerateFrameResult, audioResult: Ltx2BaseVideoGenerateAudioResult, rasterResult: Ltx2BaseVideoGenerateResult},
 *     'meanvc2/audio.revoice': array{inputs: Meanvc2AudioRevoiceInputs, formats: Meanvc2AudioRevoiceFormats, components: Meanvc2AudioRevoiceComponents, result: Meanvc2AudioRevoiceResult, framesResult: Meanvc2AudioRevoiceResult, imagesResult: Meanvc2AudioRevoiceResult, imageResult: Meanvc2AudioRevoiceResult, audioResult: Meanvc2AudioRevoiceResult, rasterResult: Meanvc2AudioRevoiceResult},
 *     'minimax_h3/video.generate': array{inputs: MinimaxH3VideoGenerateInputs, formats: MinimaxH3VideoGenerateFormats, components: MinimaxH3VideoGenerateComponents, result: MinimaxH3VideoGenerateResult, framesResult: MinimaxH3VideoGenerateVideoFramesResult, imagesResult: MinimaxH3VideoGenerateFramesResult, imageResult: MinimaxH3VideoGenerateFrameResult, audioResult: MinimaxH3VideoGenerateAudioResult, rasterResult: MinimaxH3VideoGenerateResult},
 *     'minimax_h3:base/video.generate': array{inputs: MinimaxH3BaseVideoGenerateInputs, formats: MinimaxH3BaseVideoGenerateFormats, components: MinimaxH3BaseVideoGenerateComponents, result: MinimaxH3BaseVideoGenerateResult, framesResult: MinimaxH3BaseVideoGenerateVideoFramesResult, imagesResult: MinimaxH3BaseVideoGenerateFramesResult, imageResult: MinimaxH3BaseVideoGenerateFrameResult, audioResult: MinimaxH3BaseVideoGenerateAudioResult, rasterResult: MinimaxH3BaseVideoGenerateResult},
 *     'minimax_h3:ref2va/video.generate': array{inputs: MinimaxH3Ref2vaVideoGenerateInputs, formats: MinimaxH3Ref2vaVideoGenerateFormats, components: MinimaxH3Ref2vaVideoGenerateComponents, result: MinimaxH3Ref2vaVideoGenerateResult, framesResult: MinimaxH3Ref2vaVideoGenerateVideoFramesResult, imagesResult: MinimaxH3Ref2vaVideoGenerateFramesResult, imageResult: MinimaxH3Ref2vaVideoGenerateFrameResult, audioResult: MinimaxH3Ref2vaVideoGenerateAudioResult, rasterResult: MinimaxH3Ref2vaVideoGenerateResult},
 *     'minimax_h3:ref2va_base/video.generate': array{inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, formats: MinimaxH3Ref2vaBaseVideoGenerateFormats, components: MinimaxH3Ref2vaBaseVideoGenerateComponents, result: MinimaxH3Ref2vaBaseVideoGenerateResult, framesResult: MinimaxH3Ref2vaBaseVideoGenerateVideoFramesResult, imagesResult: MinimaxH3Ref2vaBaseVideoGenerateFramesResult, imageResult: MinimaxH3Ref2vaBaseVideoGenerateFrameResult, audioResult: MinimaxH3Ref2vaBaseVideoGenerateAudioResult, rasterResult: MinimaxH3Ref2vaBaseVideoGenerateResult},
 *     'minimax_h3_image/image.edit': array{inputs: MinimaxH3ImageImageEditInputs, formats: MinimaxH3ImageImageEditFormats, components: MinimaxH3ImageImageEditComponents, result: MinimaxH3ImageImageEditResult, framesResult: MinimaxH3ImageImageEditResult, imagesResult: MinimaxH3ImageImageEditResult, imageResult: MinimaxH3ImageImageEditResult, audioResult: MinimaxH3ImageImageEditResult, rasterResult: MinimaxH3ImageImageEditResult},
 *     'minimax_music3/audio.generate': array{inputs: MinimaxMusic3AudioGenerateInputs, formats: MinimaxMusic3AudioGenerateFormats, components: MinimaxMusic3AudioGenerateComponents, result: MinimaxMusic3AudioGenerateResult, framesResult: MinimaxMusic3AudioGenerateResult, imagesResult: MinimaxMusic3AudioGenerateResult, imageResult: MinimaxMusic3AudioGenerateResult, audioResult: MinimaxMusic3AudioGenerateResult, rasterResult: MinimaxMusic3AudioGenerateResult},
 *     'moge2/image.geometry': array{inputs: Moge2ImageGeometryInputs, formats: Moge2ImageGeometryFormats, components: Moge2ImageGeometryComponents, result: Moge2ImageGeometryResult, framesResult: Moge2ImageGeometryResult, imagesResult: Moge2ImageGeometryResult, imageResult: Moge2ImageGeometryResult, audioResult: Moge2ImageGeometryResult, rasterResult: Moge2ImageGeometryResult},
 *     'moge3/image.geometry': array{inputs: Moge3ImageGeometryInputs, formats: Moge3ImageGeometryFormats, components: Moge3ImageGeometryComponents, result: Moge3ImageGeometryResult, framesResult: Moge3ImageGeometryResult, imagesResult: Moge3ImageGeometryResult, imageResult: Moge3ImageGeometryResult, audioResult: Moge3ImageGeometryResult, rasterResult: Moge3ImageGeometryResult},
 *     'moss_image/image.generate': array{inputs: MossImageImageGenerateInputs, formats: MossImageImageGenerateFormats, components: MossImageImageGenerateComponents, result: MossImageImageGenerateResult, framesResult: MossImageImageGenerateResult, imagesResult: MossImageImageGenerateResult, imageResult: MossImageImageGenerateResult, audioResult: MossImageImageGenerateResult, rasterResult: MossImageImageGenerateResult},
 *     'moss_soundeffect/audio.generate': array{inputs: MossSoundeffectAudioGenerateInputs, formats: MossSoundeffectAudioGenerateFormats, components: MossSoundeffectAudioGenerateComponents, result: MossSoundeffectAudioGenerateResult, framesResult: MossSoundeffectAudioGenerateResult, imagesResult: MossSoundeffectAudioGenerateResult, imageResult: MossSoundeffectAudioGenerateResult, audioResult: MossSoundeffectAudioGenerateResult, rasterResult: MossSoundeffectAudioGenerateResult},
 *     'moss_transcribe_diarize/audio.transcribe': array{inputs: MossTranscribeDiarizeAudioTranscribeInputs, formats: MossTranscribeDiarizeAudioTranscribeFormats, components: MossTranscribeDiarizeAudioTranscribeComponents, result: MossTranscribeDiarizeAudioTranscribeResult, framesResult: MossTranscribeDiarizeAudioTranscribeResult, imagesResult: MossTranscribeDiarizeAudioTranscribeResult, imageResult: MossTranscribeDiarizeAudioTranscribeResult, audioResult: MossTranscribeDiarizeAudioTranscribeResult, rasterResult: MossTranscribeDiarizeAudioTranscribeResult},
 *     'nafnet/image.enhance': array{inputs: NafnetImageEnhanceInputs, formats: NafnetImageEnhanceFormats, components: NafnetImageEnhanceComponents, result: NafnetImageEnhanceResult, framesResult: NafnetImageEnhanceResult, imagesResult: NafnetImageEnhanceResult, imageResult: NafnetImageEnhanceResult, audioResult: NafnetImageEnhanceResult, rasterResult: NafnetImageEnhanceResult},
 *     'nafnet:deblur/image.enhance': array{inputs: NafnetDeblurImageEnhanceInputs, formats: NafnetDeblurImageEnhanceFormats, components: NafnetDeblurImageEnhanceComponents, result: NafnetDeblurImageEnhanceResult, framesResult: NafnetDeblurImageEnhanceResult, imagesResult: NafnetDeblurImageEnhanceResult, imageResult: NafnetDeblurImageEnhanceResult, audioResult: NafnetDeblurImageEnhanceResult, rasterResult: NafnetDeblurImageEnhanceResult},
 *     'qwen3_asr/audio.transcribe': array{inputs: Qwen3AsrAudioTranscribeInputs, formats: Qwen3AsrAudioTranscribeFormats, components: Qwen3AsrAudioTranscribeComponents, result: Qwen3AsrAudioTranscribeResult, framesResult: Qwen3AsrAudioTranscribeResult, imagesResult: Qwen3AsrAudioTranscribeResult, imageResult: Qwen3AsrAudioTranscribeResult, audioResult: Qwen3AsrAudioTranscribeResult, rasterResult: Qwen3AsrAudioTranscribeResult},
 *     'qwen3_tts/audio.speech': array{inputs: Qwen3TtsAudioSpeechInputs, formats: Qwen3TtsAudioSpeechFormats, components: Qwen3TtsAudioSpeechComponents, result: Qwen3TtsAudioSpeechResult, framesResult: Qwen3TtsAudioSpeechResult, imagesResult: Qwen3TtsAudioSpeechResult, imageResult: Qwen3TtsAudioSpeechResult, audioResult: Qwen3TtsAudioSpeechResult, rasterResult: Qwen3TtsAudioSpeechResult},
 *     'qwen3_tts:voicedesign/audio.speech': array{inputs: Qwen3TtsVoicedesignAudioSpeechInputs, formats: Qwen3TtsVoicedesignAudioSpeechFormats, components: Qwen3TtsVoicedesignAudioSpeechComponents, result: Qwen3TtsVoicedesignAudioSpeechResult, framesResult: Qwen3TtsVoicedesignAudioSpeechResult, imagesResult: Qwen3TtsVoicedesignAudioSpeechResult, imageResult: Qwen3TtsVoicedesignAudioSpeechResult, audioResult: Qwen3TtsVoicedesignAudioSpeechResult, rasterResult: Qwen3TtsVoicedesignAudioSpeechResult},
 *     'qwen_image2_1/image.edit': array{inputs: QwenImage21ImageEditInputs, formats: QwenImage21ImageEditFormats, components: QwenImage21ImageEditComponents, result: QwenImage21ImageEditResult, framesResult: QwenImage21ImageEditResult, imagesResult: QwenImage21ImageEditResult, imageResult: QwenImage21ImageEditResult, audioResult: QwenImage21ImageEditResult, rasterResult: QwenImage21ImageEditResult},
 *     'qwen_image2_1/image.generate': array{inputs: QwenImage21ImageGenerateInputs, formats: QwenImage21ImageGenerateFormats, components: QwenImage21ImageGenerateComponents, result: QwenImage21ImageGenerateResult, framesResult: QwenImage21ImageGenerateResult, imagesResult: QwenImage21ImageGenerateResult, imageResult: QwenImage21ImageGenerateResult, audioResult: QwenImage21ImageGenerateResult, rasterResult: QwenImage21ImageGenerateResult},
 *     'real_cugan/image.upscale': array{inputs: RealCuganImageUpscaleInputs, formats: RealCuganImageUpscaleFormats, components: RealCuganImageUpscaleComponents, result: RealCuganImageUpscaleResult, framesResult: RealCuganImageUpscaleResult, imagesResult: RealCuganImageUpscaleResult, imageResult: RealCuganImageUpscaleResult, audioResult: RealCuganImageUpscaleResult, rasterResult: RealCuganImageUpscaleResult},
 *     'realesrgan/image.upscale': array{inputs: RealesrganImageUpscaleInputs, formats: RealesrganImageUpscaleFormats, components: RealesrganImageUpscaleComponents, result: RealesrganImageUpscaleResult, framesResult: RealesrganImageUpscaleResult, imagesResult: RealesrganImageUpscaleResult, imageResult: RealesrganImageUpscaleResult, audioResult: RealesrganImageUpscaleResult, rasterResult: RealesrganImageUpscaleResult},
 *     'realesrgan:animevideov3/image.upscale': array{inputs: RealesrganAnimevideov3ImageUpscaleInputs, formats: RealesrganAnimevideov3ImageUpscaleFormats, components: RealesrganAnimevideov3ImageUpscaleComponents, result: RealesrganAnimevideov3ImageUpscaleResult, framesResult: RealesrganAnimevideov3ImageUpscaleResult, imagesResult: RealesrganAnimevideov3ImageUpscaleResult, imageResult: RealesrganAnimevideov3ImageUpscaleResult, audioResult: RealesrganAnimevideov3ImageUpscaleResult, rasterResult: RealesrganAnimevideov3ImageUpscaleResult},
 *     'relay_vsr/video.upscale': array{inputs: RelayVsrVideoUpscaleInputs, formats: RelayVsrVideoUpscaleFormats, components: RelayVsrVideoUpscaleComponents, result: RelayVsrVideoUpscaleResult, framesResult: RelayVsrVideoUpscaleVideoFramesResult, imagesResult: RelayVsrVideoUpscaleFramesResult, imageResult: RelayVsrVideoUpscaleFrameResult, audioResult: RelayVsrVideoUpscaleAudioResult, rasterResult: RelayVsrVideoUpscaleResult},
 *     'rf_detr/image.detect': array{inputs: RfDetrImageDetectInputs, formats: RfDetrImageDetectFormats, components: RfDetrImageDetectComponents, result: RfDetrImageDetectResult, framesResult: RfDetrImageDetectResult, imagesResult: RfDetrImageDetectResult, imageResult: RfDetrImageDetectResult, audioResult: RfDetrImageDetectResult, rasterResult: RfDetrImageDetectResult},
 *     'rf_detr/video.track': array{inputs: RfDetrVideoTrackInputs, formats: RfDetrVideoTrackFormats, components: RfDetrVideoTrackComponents, result: RfDetrVideoTrackResult, framesResult: RfDetrVideoTrackResult, imagesResult: RfDetrVideoTrackResult, imageResult: RfDetrVideoTrackResult, audioResult: RfDetrVideoTrackResult, rasterResult: RfDetrVideoTrackResult},
 *     'rife/video.interpolate': array{inputs: RifeVideoInterpolateInputs, formats: RifeVideoInterpolateFormats, components: RifeVideoInterpolateComponents, result: RifeVideoInterpolateResult, framesResult: RifeVideoInterpolateVideoFramesResult, imagesResult: RifeVideoInterpolateFramesResult, imageResult: RifeVideoInterpolateFrameResult, audioResult: RifeVideoInterpolateAudioResult, rasterResult: RifeVideoInterpolateResult},
 *     'rtmw/image.pose': array{inputs: RtmwImagePoseInputs, formats: RtmwImagePoseFormats, components: RtmwImagePoseComponents, result: RtmwImagePoseResult, framesResult: RtmwImagePoseResult, imagesResult: RtmwImagePoseResult, imageResult: RtmwImagePoseResult, audioResult: RtmwImagePoseResult, rasterResult: RtmwImagePoseResult},
 *     'sam/image.segment': array{inputs: SamImageSegmentInputs, formats: SamImageSegmentFormats, components: SamImageSegmentComponents, result: SamImageSegmentResult, framesResult: SamImageSegmentResult, imagesResult: SamImageSegmentResult, imageResult: SamImageSegmentResult, audioResult: SamImageSegmentResult, rasterResult: SamImageSegmentResult},
 *     'sam2_1/image.segment': array{inputs: Sam21ImageSegmentInputs, formats: Sam21ImageSegmentFormats, components: Sam21ImageSegmentComponents, result: Sam21ImageSegmentResult, framesResult: Sam21ImageSegmentResult, imagesResult: Sam21ImageSegmentResult, imageResult: Sam21ImageSegmentResult, audioResult: Sam21ImageSegmentResult, rasterResult: Sam21ImageSegmentResult},
 *     'sam2_1/video.segment': array{inputs: Sam21VideoSegmentInputs, formats: Sam21VideoSegmentFormats, components: Sam21VideoSegmentComponents, result: Sam21VideoSegmentResult, framesResult: Sam21VideoSegmentVideoFramesResult, imagesResult: Sam21VideoSegmentFramesResult, imageResult: Sam21VideoSegmentFrameResult, audioResult: Sam21VideoSegmentResult, rasterResult: Sam21VideoSegmentResult},
 *     'sam3/image.segment': array{inputs: Sam3ImageSegmentInputs, formats: Sam3ImageSegmentFormats, components: Sam3ImageSegmentComponents, result: Sam3ImageSegmentResult, framesResult: Sam3ImageSegmentResult, imagesResult: Sam3ImageSegmentResult, imageResult: Sam3ImageSegmentResult, audioResult: Sam3ImageSegmentResult, rasterResult: Sam3ImageSegmentResult},
 *     'sam3_1/image.segment': array{inputs: Sam31ImageSegmentInputs, formats: Sam31ImageSegmentFormats, components: Sam31ImageSegmentComponents, result: Sam31ImageSegmentResult, framesResult: Sam31ImageSegmentResult, imagesResult: Sam31ImageSegmentResult, imageResult: Sam31ImageSegmentResult, audioResult: Sam31ImageSegmentResult, rasterResult: Sam31ImageSegmentResult},
 *     'sam3_1/video.segment': array{inputs: Sam31VideoSegmentInputs, formats: Sam31VideoSegmentFormats, components: Sam31VideoSegmentComponents, result: Sam31VideoSegmentResult, framesResult: Sam31VideoSegmentVideoFramesResult, imagesResult: Sam31VideoSegmentFramesResult, imageResult: Sam31VideoSegmentFrameResult, audioResult: Sam31VideoSegmentResult, rasterResult: Sam31VideoSegmentResult},
 *     'seedvr2/video.upscale': array{inputs: Seedvr2VideoUpscaleInputs, formats: Seedvr2VideoUpscaleFormats, components: Seedvr2VideoUpscaleComponents, result: Seedvr2VideoUpscaleResult, framesResult: Seedvr2VideoUpscaleVideoFramesResult, imagesResult: Seedvr2VideoUpscaleFramesResult, imageResult: Seedvr2VideoUpscaleFrameResult, audioResult: Seedvr2VideoUpscaleAudioResult, rasterResult: Seedvr2VideoUpscaleResult},
 *     'sidon/audio.enhance': array{inputs: SidonAudioEnhanceInputs, formats: SidonAudioEnhanceFormats, components: SidonAudioEnhanceComponents, result: SidonAudioEnhanceResult, framesResult: SidonAudioEnhanceResult, imagesResult: SidonAudioEnhanceResult, imageResult: SidonAudioEnhanceResult, audioResult: SidonAudioEnhanceResult, rasterResult: SidonAudioEnhanceResult},
 *     'siglip2/image.embed': array{inputs: Siglip2ImageEmbedInputs, formats: Siglip2ImageEmbedFormats, components: Siglip2ImageEmbedComponents, result: Siglip2ImageEmbedResult, framesResult: Siglip2ImageEmbedResult, imagesResult: Siglip2ImageEmbedResult, imageResult: Siglip2ImageEmbedResult, audioResult: Siglip2ImageEmbedResult, rasterResult: Siglip2ImageEmbedResult},
 *     'siglip2/text.embed': array{inputs: Siglip2TextEmbedInputs, formats: Siglip2TextEmbedFormats, components: Siglip2TextEmbedComponents, result: Siglip2TextEmbedResult, framesResult: Siglip2TextEmbedResult, imagesResult: Siglip2TextEmbedResult, imageResult: Siglip2TextEmbedResult, audioResult: Siglip2TextEmbedResult, rasterResult: Siglip2TextEmbedResult},
 *     'stable_audio/audio.generate': array{inputs: StableAudioAudioGenerateInputs, formats: StableAudioAudioGenerateFormats, components: StableAudioAudioGenerateComponents, result: StableAudioAudioGenerateResult, framesResult: StableAudioAudioGenerateResult, imagesResult: StableAudioAudioGenerateResult, imageResult: StableAudioAudioGenerateResult, audioResult: StableAudioAudioGenerateResult, rasterResult: StableAudioAudioGenerateResult},
 *     'transnet2/video.shots': array{inputs: Transnet2VideoShotsInputs, formats: Transnet2VideoShotsFormats, components: Transnet2VideoShotsComponents, result: Transnet2VideoShotsResult, framesResult: Transnet2VideoShotsResult, imagesResult: Transnet2VideoShotsResult, imageResult: Transnet2VideoShotsResult, audioResult: Transnet2VideoShotsResult, rasterResult: Transnet2VideoShotsResult},
 *     'video_depth_anything/video.geometry': array{inputs: VideoDepthAnythingVideoGeometryInputs, formats: VideoDepthAnythingVideoGeometryFormats, components: VideoDepthAnythingVideoGeometryComponents, result: VideoDepthAnythingVideoGeometryResult, framesResult: VideoDepthAnythingVideoGeometryVideoFramesResult, imagesResult: VideoDepthAnythingVideoGeometryFramesResult, imageResult: VideoDepthAnythingVideoGeometryFrameResult, audioResult: VideoDepthAnythingVideoGeometryResult, rasterResult: VideoDepthAnythingVideoGeometryRasterResult},
 *     'video_depth_anything:metric/video.geometry': array{inputs: VideoDepthAnythingMetricVideoGeometryInputs, formats: VideoDepthAnythingMetricVideoGeometryFormats, components: VideoDepthAnythingMetricVideoGeometryComponents, result: VideoDepthAnythingMetricVideoGeometryResult, framesResult: VideoDepthAnythingMetricVideoGeometryVideoFramesResult, imagesResult: VideoDepthAnythingMetricVideoGeometryFramesResult, imageResult: VideoDepthAnythingMetricVideoGeometryFrameResult, audioResult: VideoDepthAnythingMetricVideoGeometryResult, rasterResult: VideoDepthAnythingMetricVideoGeometryRasterResult},
 *     'videomae/video.classify': array{inputs: VideomaeVideoClassifyInputs, formats: VideomaeVideoClassifyFormats, components: VideomaeVideoClassifyComponents, result: VideomaeVideoClassifyResult, framesResult: VideomaeVideoClassifyResult, imagesResult: VideomaeVideoClassifyResult, imageResult: VideomaeVideoClassifyResult, audioResult: VideomaeVideoClassifyResult, rasterResult: VideomaeVideoClassifyResult},
 *     'videoprism/text.embed': array{inputs: VideoprismTextEmbedInputs, formats: VideoprismTextEmbedFormats, components: VideoprismTextEmbedComponents, result: VideoprismTextEmbedResult, framesResult: VideoprismTextEmbedResult, imagesResult: VideoprismTextEmbedResult, imageResult: VideoprismTextEmbedResult, audioResult: VideoprismTextEmbedResult, rasterResult: VideoprismTextEmbedResult},
 *     'videoprism/video.embed': array{inputs: VideoprismVideoEmbedInputs, formats: VideoprismVideoEmbedFormats, components: VideoprismVideoEmbedComponents, result: VideoprismVideoEmbedResult, framesResult: VideoprismVideoEmbedResult, imagesResult: VideoprismVideoEmbedResult, imageResult: VideoprismVideoEmbedResult, audioResult: VideoprismVideoEmbedResult, rasterResult: VideoprismVideoEmbedResult},
 *     'vitmatte/image.matte': array{inputs: VitmatteImageMatteInputs, formats: VitmatteImageMatteFormats, components: VitmatteImageMatteComponents, result: VitmatteImageMatteResult, framesResult: VitmatteImageMatteResult, imagesResult: VitmatteImageMatteResult, imageResult: VitmatteImageMatteResult, audioResult: VitmatteImageMatteResult, rasterResult: VitmatteImageMatteResult},
 *     'voice_isolator/audio.enhance': array{inputs: VoiceIsolatorAudioEnhanceInputs, formats: VoiceIsolatorAudioEnhanceFormats, components: VoiceIsolatorAudioEnhanceComponents, result: VoiceIsolatorAudioEnhanceResult, framesResult: VoiceIsolatorAudioEnhanceResult, imagesResult: VoiceIsolatorAudioEnhanceResult, imageResult: VoiceIsolatorAudioEnhanceResult, audioResult: VoiceIsolatorAudioEnhanceResult, rasterResult: VoiceIsolatorAudioEnhanceResult},
 *     'voxcpm2/audio.speech': array{inputs: Voxcpm2AudioSpeechInputs, formats: Voxcpm2AudioSpeechFormats, components: Voxcpm2AudioSpeechComponents, result: Voxcpm2AudioSpeechResult, framesResult: Voxcpm2AudioSpeechResult, imagesResult: Voxcpm2AudioSpeechResult, imageResult: Voxcpm2AudioSpeechResult, audioResult: Voxcpm2AudioSpeechResult, rasterResult: Voxcpm2AudioSpeechResult},
 *     'yue2/audio.generate': array{inputs: Yue2AudioGenerateInputs, formats: Yue2AudioGenerateFormats, components: Yue2AudioGenerateComponents, result: Yue2AudioGenerateResult, framesResult: Yue2AudioGenerateResult, imagesResult: Yue2AudioGenerateResult, imageResult: Yue2AudioGenerateResult, audioResult: Yue2AudioGenerateResult, rasterResult: Yue2AudioGenerateResult},
 *     'yunet/image.detect': array{inputs: YunetImageDetectInputs, formats: YunetImageDetectFormats, components: YunetImageDetectComponents, result: YunetImageDetectResult, framesResult: YunetImageDetectResult, imagesResult: YunetImageDetectResult, imageResult: YunetImageDetectResult, audioResult: YunetImageDetectResult, rasterResult: YunetImageDetectResult},
 *     'z_image/image.generate': array{inputs: ZImageImageGenerateInputs, formats: ZImageImageGenerateFormats, components: ZImageImageGenerateComponents, result: ZImageImageGenerateResult, framesResult: ZImageImageGenerateResult, imagesResult: ZImageImageGenerateResult, imageResult: ZImageImageGenerateResult, audioResult: ZImageImageGenerateResult, rasterResult: ZImageImageGenerateResult},
 *     'zonos2/audio.speech': array{inputs: Zonos2AudioSpeechInputs, formats: Zonos2AudioSpeechFormats, components: Zonos2AudioSpeechComponents, result: Zonos2AudioSpeechResult, framesResult: Zonos2AudioSpeechResult, imagesResult: Zonos2AudioSpeechResult, imageResult: Zonos2AudioSpeechResult, audioResult: Zonos2AudioSpeechResult, rasterResult: Zonos2AudioSpeechResult},
 *     'zonos3/audio.speech': array{inputs: Zonos3AudioSpeechInputs, formats: Zonos3AudioSpeechFormats, components: Zonos3AudioSpeechComponents, result: Zonos3AudioSpeechResult, framesResult: Zonos3AudioSpeechResult, imagesResult: Zonos3AudioSpeechResult, imageResult: Zonos3AudioSpeechResult, audioResult: Zonos3AudioSpeechResult, rasterResult: Zonos3AudioSpeechResult},
 * }
 * @phpstan-type Kind key-of<KindMap>
 * @phpstan-type Model Kind|array{kind: 'ace_step/audio.generate', components?: AceStepAudioGenerateComponents|null}|array{kind: 'anima/image.generate', components?: AnimaImageGenerateComponents|null}|array{kind: 'anyline/image.lineart', components?: AnylineImageLineartComponents|null}|array{kind: 'beat_this/audio.beats', components?: BeatThisAudioBeatsComponents|null}|array{kind: 'ben2/image.matte', components?: Ben2ImageMatteComponents|null}|array{kind: 'birefnet/image.matte', components?: BirefnetImageMatteComponents|null}|array{kind: 'birefnet:matting/image.matte', components?: BirefnetMattingImageMatteComponents|null}|array{kind: 'bs_roformer/audio.separate', components?: BsRoformerAudioSeparateComponents|null}|array{kind: 'chatterbox/audio.revoice', components?: ChatterboxAudioRevoiceComponents|null}|array{kind: 'chatterbox/audio.speech', components?: ChatterboxAudioSpeechComponents|null}|array{kind: 'cohere_asr2/audio.transcribe', components?: CohereAsr2AudioTranscribeComponents|null}|array{kind: 'cosyvoice3/audio.revoice', components?: Cosyvoice3AudioRevoiceComponents|null}|array{kind: 'cosyvoice3/audio.speech', components?: Cosyvoice3AudioSpeechComponents|null}|array{kind: 'cotracker3/video.track', components?: Cotracker3VideoTrackComponents|null}|array{kind: 'ddcolor/image.colorize', components?: DdcolorImageColorizeComponents|null}|array{kind: 'depth_anything3/image.geometry', components?: DepthAnything3ImageGeometryComponents|null}|array{kind: 'depth_anything3:video/video.geometry', components?: DepthAnything3VideoVideoGeometryComponents|null}|array{kind: 'dinov2/image.embed', components?: Dinov2ImageEmbedComponents|null}|array{kind: 'dwpose/image.pose', components?: DwposeImagePoseComponents|null}|array{kind: 'fgt/video.inpaint', components?: FgtVideoInpaintComponents|null}|array{kind: 'fibo2/image.edit', components?: Fibo2ImageEditComponents|null}|array{kind: 'fibo2/image.generate', components?: Fibo2ImageGenerateComponents|null}|array{kind: 'fish_drama3/audio.speech', components?: FishDrama3AudioSpeechComponents|null}|array{kind: 'flux3/image.edit', components?: Flux3ImageEditComponents|null}|array{kind: 'flux3/image.generate', components?: Flux3ImageGenerateComponents|null}|array{kind: 'git/image.caption', components?: GitImageCaptionComponents|null}|array{kind: 'git:vatex/video.caption', components?: GitVatexVideoCaptionComponents|null}|array{kind: 'htdemucs/audio.separate', components?: HtdemucsAudioSeparateComponents|null}|array{kind: 'ideogram4/image.generate', components?: Ideogram4ImageGenerateComponents|null}|array{kind: 'irodori_tts/audio.speech', components?: IrodoriTtsAudioSpeechComponents|null}|array{kind: 'kandinsky_imagesr/image.upscale', components?: KandinskyImagesrImageUpscaleComponents|null}|array{kind: 'krea2/image.generate', components?: Krea2ImageGenerateComponents|null}|array{kind: 'lama/image.inpaint', components?: LamaImageInpaintComponents|null}|array{kind: 'ltx2/video.generate', components?: Ltx2VideoGenerateComponents|null}|array{kind: 'ltx2:base/video.generate', components?: Ltx2BaseVideoGenerateComponents|null}|array{kind: 'meanvc2/audio.revoice', components?: Meanvc2AudioRevoiceComponents|null}|array{kind: 'minimax_h3/video.generate', components?: MinimaxH3VideoGenerateComponents|null}|array{kind: 'minimax_h3:base/video.generate', components?: MinimaxH3BaseVideoGenerateComponents|null}|array{kind: 'minimax_h3:ref2va/video.generate', components?: MinimaxH3Ref2vaVideoGenerateComponents|null}|array{kind: 'minimax_h3:ref2va_base/video.generate', components?: MinimaxH3Ref2vaBaseVideoGenerateComponents|null}|array{kind: 'minimax_h3_image/image.edit', components?: MinimaxH3ImageImageEditComponents|null}|array{kind: 'minimax_music3/audio.generate', components?: MinimaxMusic3AudioGenerateComponents|null}|array{kind: 'moge2/image.geometry', components?: Moge2ImageGeometryComponents|null}|array{kind: 'moge3/image.geometry', components?: Moge3ImageGeometryComponents|null}|array{kind: 'moss_image/image.generate', components?: MossImageImageGenerateComponents|null}|array{kind: 'moss_soundeffect/audio.generate', components?: MossSoundeffectAudioGenerateComponents|null}|array{kind: 'moss_transcribe_diarize/audio.transcribe', components?: MossTranscribeDiarizeAudioTranscribeComponents|null}|array{kind: 'nafnet/image.enhance', components?: NafnetImageEnhanceComponents|null}|array{kind: 'nafnet:deblur/image.enhance', components?: NafnetDeblurImageEnhanceComponents|null}|array{kind: 'qwen3_asr/audio.transcribe', components?: Qwen3AsrAudioTranscribeComponents|null}|array{kind: 'qwen3_tts/audio.speech', components?: Qwen3TtsAudioSpeechComponents|null}|array{kind: 'qwen3_tts:voicedesign/audio.speech', components?: Qwen3TtsVoicedesignAudioSpeechComponents|null}|array{kind: 'qwen_image2_1/image.edit', components?: QwenImage21ImageEditComponents|null}|array{kind: 'qwen_image2_1/image.generate', components?: QwenImage21ImageGenerateComponents|null}|array{kind: 'real_cugan/image.upscale', components?: RealCuganImageUpscaleComponents|null}|array{kind: 'realesrgan/image.upscale', components?: RealesrganImageUpscaleComponents|null}|array{kind: 'realesrgan:animevideov3/image.upscale', components?: RealesrganAnimevideov3ImageUpscaleComponents|null}|array{kind: 'relay_vsr/video.upscale', components?: RelayVsrVideoUpscaleComponents|null}|array{kind: 'rf_detr/image.detect', components?: RfDetrImageDetectComponents|null}|array{kind: 'rf_detr/video.track', components?: RfDetrVideoTrackComponents|null}|array{kind: 'rife/video.interpolate', components?: RifeVideoInterpolateComponents|null}|array{kind: 'rtmw/image.pose', components?: RtmwImagePoseComponents|null}|array{kind: 'sam/image.segment', components?: SamImageSegmentComponents|null}|array{kind: 'sam2_1/image.segment', components?: Sam21ImageSegmentComponents|null}|array{kind: 'sam2_1/video.segment', components?: Sam21VideoSegmentComponents|null}|array{kind: 'sam3/image.segment', components?: Sam3ImageSegmentComponents|null}|array{kind: 'sam3_1/image.segment', components?: Sam31ImageSegmentComponents|null}|array{kind: 'sam3_1/video.segment', components?: Sam31VideoSegmentComponents|null}|array{kind: 'seedvr2/video.upscale', components?: Seedvr2VideoUpscaleComponents|null}|array{kind: 'sidon/audio.enhance', components?: SidonAudioEnhanceComponents|null}|array{kind: 'siglip2/image.embed', components?: Siglip2ImageEmbedComponents|null}|array{kind: 'siglip2/text.embed', components?: Siglip2TextEmbedComponents|null}|array{kind: 'stable_audio/audio.generate', components?: StableAudioAudioGenerateComponents|null}|array{kind: 'transnet2/video.shots', components?: Transnet2VideoShotsComponents|null}|array{kind: 'video_depth_anything/video.geometry', components?: VideoDepthAnythingVideoGeometryComponents|null}|array{kind: 'video_depth_anything:metric/video.geometry', components?: VideoDepthAnythingMetricVideoGeometryComponents|null}|array{kind: 'videomae/video.classify', components?: VideomaeVideoClassifyComponents|null}|array{kind: 'videoprism/text.embed', components?: VideoprismTextEmbedComponents|null}|array{kind: 'videoprism/video.embed', components?: VideoprismVideoEmbedComponents|null}|array{kind: 'vitmatte/image.matte', components?: VitmatteImageMatteComponents|null}|array{kind: 'voice_isolator/audio.enhance', components?: VoiceIsolatorAudioEnhanceComponents|null}|array{kind: 'voxcpm2/audio.speech', components?: Voxcpm2AudioSpeechComponents|null}|array{kind: 'yue2/audio.generate', components?: Yue2AudioGenerateComponents|null}|array{kind: 'yunet/image.detect', components?: YunetImageDetectComponents|null}|array{kind: 'z_image/image.generate', components?: ZImageImageGenerateComponents|null}|array{kind: 'zonos2/audio.speech', components?: Zonos2AudioSpeechComponents|null}|array{kind: 'zonos3/audio.speech', components?: Zonos3AudioSpeechComponents|null}
 */
final class Kinds
{
    /** The input keys of each kind that hold files. */
    public const MEDIA_INPUTS = [
        'ace_step/audio.generate' => [],
        'anima/image.generate' => [],
        'anyline/image.lineart' => ['images'],
        'beat_this/audio.beats' => ['audios'],
        'ben2/image.matte' => ['images'],
        'birefnet/image.matte' => ['images'],
        'birefnet:matting/image.matte' => ['images'],
        'bs_roformer/audio.separate' => ['audios'],
        'chatterbox/audio.revoice' => ['audios', 'references'],
        'chatterbox/audio.speech' => ['references'],
        'cohere_asr2/audio.transcribe' => ['audios'],
        'cosyvoice3/audio.revoice' => ['audios', 'references'],
        'cosyvoice3/audio.speech' => ['references'],
        'cotracker3/video.track' => ['videos'],
        'ddcolor/image.colorize' => ['images'],
        'depth_anything3/image.geometry' => ['images'],
        'depth_anything3:video/video.geometry' => ['videos'],
        'dinov2/image.embed' => ['images'],
        'dwpose/image.pose' => ['images'],
        'fgt/video.inpaint' => ['masks', 'videos'],
        'fibo2/image.edit' => ['images'],
        'fibo2/image.generate' => [],
        'fish_drama3/audio.speech' => ['previousTakes', 'references'],
        'flux3/image.edit' => ['images'],
        'flux3/image.generate' => [],
        'git/image.caption' => ['images'],
        'git:vatex/video.caption' => ['videos'],
        'htdemucs/audio.separate' => ['audios'],
        'ideogram4/image.generate' => [],
        'irodori_tts/audio.speech' => ['references'],
        'kandinsky_imagesr/image.upscale' => ['images'],
        'krea2/image.generate' => [],
        'lama/image.inpaint' => ['images', 'masks'],
        'ltx2/video.generate' => ['images'],
        'ltx2:base/video.generate' => ['images'],
        'meanvc2/audio.revoice' => ['audios', 'references'],
        'minimax_h3/video.generate' => ['images'],
        'minimax_h3:base/video.generate' => ['images'],
        'minimax_h3:ref2va/video.generate' => ['audios', 'guideAudios', 'guideImages', 'images', 'videos'],
        'minimax_h3:ref2va_base/video.generate' => ['audios', 'guideAudios', 'guideImages', 'images', 'videos'],
        'minimax_h3_image/image.edit' => ['images'],
        'minimax_music3/audio.generate' => [],
        'moge2/image.geometry' => ['images'],
        'moge3/image.geometry' => ['images'],
        'moss_image/image.generate' => [],
        'moss_soundeffect/audio.generate' => [],
        'moss_transcribe_diarize/audio.transcribe' => ['audios'],
        'nafnet/image.enhance' => ['images'],
        'nafnet:deblur/image.enhance' => ['images'],
        'qwen3_asr/audio.transcribe' => ['audios'],
        'qwen3_tts/audio.speech' => ['references'],
        'qwen3_tts:voicedesign/audio.speech' => [],
        'qwen_image2_1/image.edit' => ['images'],
        'qwen_image2_1/image.generate' => [],
        'real_cugan/image.upscale' => ['images'],
        'realesrgan/image.upscale' => ['images'],
        'realesrgan:animevideov3/image.upscale' => ['images'],
        'relay_vsr/video.upscale' => ['videos'],
        'rf_detr/image.detect' => ['images'],
        'rf_detr/video.track' => ['videos'],
        'rife/video.interpolate' => ['videos'],
        'rtmw/image.pose' => ['images'],
        'sam/image.segment' => ['images'],
        'sam2_1/image.segment' => ['images'],
        'sam2_1/video.segment' => ['videos'],
        'sam3/image.segment' => ['images'],
        'sam3_1/image.segment' => ['images'],
        'sam3_1/video.segment' => ['videos'],
        'seedvr2/video.upscale' => ['videos'],
        'sidon/audio.enhance' => ['audios'],
        'siglip2/image.embed' => ['images'],
        'siglip2/text.embed' => [],
        'stable_audio/audio.generate' => [],
        'transnet2/video.shots' => ['videos'],
        'video_depth_anything/video.geometry' => ['videos'],
        'video_depth_anything:metric/video.geometry' => ['videos'],
        'videomae/video.classify' => ['videos'],
        'videoprism/text.embed' => [],
        'videoprism/video.embed' => ['videos'],
        'vitmatte/image.matte' => ['images', 'masks'],
        'voice_isolator/audio.enhance' => ['audios'],
        'voxcpm2/audio.speech' => ['references'],
        'yue2/audio.generate' => [],
        'yunet/image.detect' => ['images'],
        'z_image/image.generate' => [],
        'zonos2/audio.speech' => ['references'],
        'zonos3/audio.speech' => ['references'],
    ];

    /** The class of each output type. */
    public const OUTPUT_CLASSES = [
        'audio' => Audio::class,
        'beats' => Beats::class,
        'cameras' => Cameras::class,
        'caption' => Caption::class,
        'classes' => Classes::class,
        'detections' => Detections::class,
        'embedding' => Embedding::class,
        'faces' => Faces::class,
        'image' => Image::class,
        'images' => Images::class,
        'intrinsics' => Intrinsics::class,
        'poses' => Poses::class,
        'raster' => Raster::class,
        'shots' => Shots::class,
        'tracks' => Tracks::class,
        'trajectories' => Trajectories::class,
        'transcript' => Transcript::class,
        'video' => Video::class,
    ];
}
