# Generated from openapi.json by scripts/generate.py. Do not edit.
from __future__ import annotations

import os
from collections.abc import Mapping
from typing import TYPE_CHECKING, Any, Literal, NotRequired, TypedDict, cast, overload

from ._outputs import Audio, Image, Images, Result, Video

if TYPE_CHECKING:
    from ._client import Job, LogCallback, ProgressCallback

ErrorCode = Literal["INPUT_INVALID", "UNSUPPORTED", "MODEL_UNAVAILABLE", "NOT_FOUND", "JOB_CONFLICT", "UNAUTHORIZED", "PAYLOAD_TOO_LARGE", "REQUEST_TIMEOUT", "OUT_OF_MEMORY", "CANCELLED", "VERSION_MISMATCH", "INTERNAL"]
"""The server's error codes."""

Kind = Literal["ace_step/audio.generate", "anima/image.generate", "fibo2/image.edit", "fibo2/image.generate", "fish_drama3/audio.speech", "flux3/image.edit", "flux3/image.generate", "ideogram4/image.generate", "irodori_tts/audio.speech", "kandinsky_imagesr/image.upscale", "krea2/image.generate", "ltx2/video.generate", "minimax_h3_fl2va/video.generate", "minimax_h3_image/image.edit", "minimax_h3_ref2va/audio.generate", "minimax_h3_ref2va/image.generate", "minimax_h3_ref2va/video.generate", "minimax_music3/audio.generate", "moss_image/image.generate", "moss_soundeffect/audio.generate", "qwen3_tts/audio.speech", "qwen3_tts_design/audio.speech", "qwen_image/image.edit", "qwen_image/image.generate", "relay_vsr/video.upscale", "seedvr2/video.upscale", "stable_audio/audio.generate", "voxcpm2/audio.speech", "yue2/audio.generate", "z_image/image.generate", "zonos2/audio.speech", "zonos3/audio.speech"]

Family = Literal["ace_step", "anima", "fibo2", "fish_drama3", "flux3", "ideogram4", "irodori_tts", "kandinsky_imagesr", "krea2", "ltx2", "minimax_h3_fl2va", "minimax_h3_image", "minimax_h3_ref2va", "minimax_music3", "moss_image", "moss_soundeffect", "qwen3_tts", "qwen3_tts_design", "qwen_image", "relay_vsr", "seedvr2", "stable_audio", "voxcpm2", "yue2", "z_image", "zonos2", "zonos3"]

class PathRef(TypedDict):
    path: str


class UploadRef(TypedDict):
    upload: str


Media = str | os.PathLike[str] | PathRef | UploadRef
"""A media file: its path, or a reference as the request JSON holds it."""


class GuideMedia(TypedDict):
    frame: int
    path: NotRequired[str]
    upload: NotRequired[str]


class VideoFrames(TypedDict):
    frames: list[Media]
    fps: float
    audio: NotRequired[Media]


VideoInput = Media | VideoFrames
"""A WebM file, or a video given as frames."""


class IntegerFpsVideoFrames(TypedDict):
    frames: list[Media]
    fps: int
    audio: NotRequired[Media]


IntegerFpsVideoInput = Media | IntegerFpsVideoFrames
"""A WebM file, or a video given as frames at a whole fps."""


class Lora(TypedDict):
    file: str
    sha256: NotRequired[str]
    strength: NotRequired[float]
    url: NotRequired[str]


class Component(TypedDict, total=False):
    file: str
    sha256: str
    url: str


class ComponentWithLoras(TypedDict, total=False):
    file: str
    loras: list[Lora]
    sha256: str
    url: str


class AudioFormats(TypedDict, total=False):
    audio: Literal["wav", "ogg"]


class VideoFormats(TypedDict, total=False):
    video: Literal["webm"]


class VideoFrameFormats(TypedDict):
    video: Literal["png"]
    audio: NotRequired[Literal["wav", "ogg"]]


MEDIA_INPUTS: dict[str, tuple[str, ...]] = {
    "ace_step/audio.generate": (),
    "anima/image.generate": (),
    "fibo2/image.edit": ("images",),
    "fibo2/image.generate": (),
    "fish_drama3/audio.speech": ("audios",),
    "flux3/image.edit": ("images",),
    "flux3/image.generate": (),
    "ideogram4/image.generate": (),
    "irodori_tts/audio.speech": ("audios",),
    "kandinsky_imagesr/image.upscale": ("images",),
    "krea2/image.generate": (),
    "ltx2/video.generate": ("images",),
    "minimax_h3_fl2va/video.generate": ("images",),
    "minimax_h3_image/image.edit": ("images",),
    "minimax_h3_ref2va/audio.generate": ("audios", "images",),
    "minimax_h3_ref2va/image.generate": ("images",),
    "minimax_h3_ref2va/video.generate": ("audios", "guideAudios", "guideImages", "images", "videos",),
    "minimax_music3/audio.generate": (),
    "moss_image/image.generate": (),
    "moss_soundeffect/audio.generate": (),
    "qwen3_tts/audio.speech": ("audios",),
    "qwen3_tts_design/audio.speech": (),
    "qwen_image/image.edit": ("images",),
    "qwen_image/image.generate": (),
    "relay_vsr/video.upscale": ("videos",),
    "seedvr2/video.upscale": ("videos",),
    "stable_audio/audio.generate": (),
    "voxcpm2/audio.speech": ("audios",),
    "yue2/audio.generate": (),
    "z_image/image.generate": (),
    "zonos2/audio.speech": ("audios",),
    "zonos3/audio.speech": ("audios",),
}
"""The input keys of each kind that hold files."""


class AceStepAudioGenerateInputs(TypedDict):
    """The inputs of "ace_step/audio.generate"."""

    lyrics: NotRequired[str]
    prompt: str


class AceStepAudioGenerateParams(TypedDict, total=False):
    """The params of "ace_step/audio.generate"; an absent key takes the default."""

    bpm: int
    cfgScale: float
    duration: float
    keyscale: str
    language: str
    seed: int
    steps: int
    timesignature: str


class AceStepAudioGenerateComponents(TypedDict, total=False):
    """The components of "ace_step/audio.generate"; an absent key takes the default."""

    model: Component


class AceStepAudioGenerateResult(Result):
    """The result of "ace_step/audio.generate"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class AnimaImageGenerateInputs(TypedDict):
    """The inputs of "anima/image.generate"."""

    height: int
    negativePrompt: NotRequired[str]
    prompt: str
    width: int


class AnimaImageGenerateParams(TypedDict, total=False):
    """The params of "anima/image.generate"; an absent key takes the default."""

    cfgScale: float
    sampler: Literal["euler"]
    scheduler: Literal["simple"]
    seed: int
    steps: int


class AnimaImageGenerateComponents(TypedDict, total=False):
    """The components of "anima/image.generate"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class AnimaImageGenerateResult(Result):
    """The result of "anima/image.generate"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class Fibo2ImageEditInputs(TypedDict):
    """The inputs of "fibo2/image.edit"."""

    height: int
    images: list[Media]
    negativePrompt: NotRequired[str]
    prompt: str
    width: int


class Fibo2ImageEditParams(TypedDict, total=False):
    """The params of "fibo2/image.edit"; an absent key takes the default."""

    cfgScale: float
    sampler: Literal["euler"]
    scheduler: Literal["simple"]
    seed: int
    steps: int


class Fibo2ImageEditComponents(TypedDict, total=False):
    """The components of "fibo2/image.edit"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class Fibo2ImageEditResult(Result):
    """The result of "fibo2/image.edit"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class Fibo2ImageGenerateInputs(TypedDict):
    """The inputs of "fibo2/image.generate"."""

    height: int
    negativePrompt: NotRequired[str]
    prompt: str
    width: int


class Fibo2ImageGenerateParams(TypedDict, total=False):
    """The params of "fibo2/image.generate"; an absent key takes the default."""

    cfgScale: float
    sampler: Literal["euler"]
    scheduler: Literal["simple"]
    seed: int
    steps: int


class Fibo2ImageGenerateComponents(TypedDict, total=False):
    """The components of "fibo2/image.generate"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class Fibo2ImageGenerateResult(Result):
    """The result of "fibo2/image.generate"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class FishDrama3AudioSpeechInputs(TypedDict):
    """The inputs of "fish_drama3/audio.speech"."""

    audios: NotRequired[list[Media]]
    prompt: str
    referenceText: NotRequired[str]


class FishDrama3AudioSpeechParams(TypedDict, total=False):
    """The params of "fish_drama3/audio.speech"; an absent key takes the default."""

    maxFrames: int
    seed: int
    shortenLongPauses: bool


class FishDrama3AudioSpeechComponents(TypedDict, total=False):
    """The components of "fish_drama3/audio.speech"; an absent key takes the default."""

    asr: Component
    model: Component


class FishDrama3AudioSpeechResult(Result):
    """The result of "fish_drama3/audio.speech"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class Flux3ImageEditInputs(TypedDict):
    """The inputs of "flux3/image.edit"."""

    height: int
    images: list[Media]
    prompt: str
    width: int


class Flux3ImageEditParams(TypedDict, total=False):
    """The params of "flux3/image.edit"; an absent key takes the default."""

    cfgScale: float
    sampler: Literal["euler"]
    scheduler: Literal["simple"]
    seed: int
    steps: int


class Flux3ImageEditComponents(TypedDict, total=False):
    """The components of "flux3/image.edit"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class Flux3ImageEditResult(Result):
    """The result of "flux3/image.edit"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class Flux3ImageGenerateInputs(TypedDict):
    """The inputs of "flux3/image.generate"."""

    height: int
    prompt: str
    width: int


class Flux3ImageGenerateParams(TypedDict, total=False):
    """The params of "flux3/image.generate"; an absent key takes the default."""

    cfgScale: float
    sampler: Literal["euler"]
    scheduler: Literal["simple"]
    seed: int
    steps: int


class Flux3ImageGenerateComponents(TypedDict, total=False):
    """The components of "flux3/image.generate"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class Flux3ImageGenerateResult(Result):
    """The result of "flux3/image.generate"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class Ideogram4ImageGenerateInputs(TypedDict):
    """The inputs of "ideogram4/image.generate"."""

    height: int
    prompt: str
    width: int


class Ideogram4ImageGenerateParams(TypedDict, total=False):
    """The params of "ideogram4/image.generate"; an absent key takes the default."""

    cfgScale: float
    sampler: Literal["euler"]
    scheduler: Literal["logit_normal"]
    seed: int
    steps: int


class Ideogram4ImageGenerateComponents(TypedDict, total=False):
    """The components of "ideogram4/image.generate"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    uncondDiffusionModel: Component
    vae: Component


class Ideogram4ImageGenerateResult(Result):
    """The result of "ideogram4/image.generate"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class IrodoriTtsAudioSpeechInputs(TypedDict):
    """The inputs of "irodori_tts/audio.speech"."""

    audios: NotRequired[list[Media]]
    instruct: NotRequired[str]
    prompt: str


class IrodoriTtsAudioSpeechParams(TypedDict, total=False):
    """The params of "irodori_tts/audio.speech"; an absent key takes the default."""

    seed: int
    steps: int


class IrodoriTtsAudioSpeechComponents(TypedDict, total=False):
    """The components of "irodori_tts/audio.speech"; an absent key takes the default."""

    model: Component


class IrodoriTtsAudioSpeechResult(Result):
    """The result of "irodori_tts/audio.speech"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class KandinskyImagesrImageUpscaleInputs(TypedDict):
    """The inputs of "kandinsky_imagesr/image.upscale"."""

    images: list[Media]


class KandinskyImagesrImageUpscaleParams(TypedDict, total=False):
    """The params of "kandinsky_imagesr/image.upscale"; an absent key takes the default."""

    scale: int


class KandinskyImagesrImageUpscaleComponents(TypedDict, total=False):
    """The components of "kandinsky_imagesr/image.upscale"; an absent key takes the default."""

    diffusionModel: Component
    vae: Component


class KandinskyImagesrImageUpscaleResult(Result):
    """The result of "kandinsky_imagesr/image.upscale"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class Krea2ImageGenerateInputs(TypedDict):
    """The inputs of "krea2/image.generate"."""

    height: int
    prompt: str
    width: int


class Krea2ImageGenerateParams(TypedDict, total=False):
    """The params of "krea2/image.generate"; an absent key takes the default."""

    cfgScale: float
    sampler: Literal["euler"]
    scheduler: Literal["simple"]
    seed: int
    steps: int


class Krea2ImageGenerateComponents(TypedDict, total=False):
    """The components of "krea2/image.generate"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class Krea2ImageGenerateResult(Result):
    """The result of "krea2/image.generate"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class Ltx2VideoGenerateInputs(TypedDict):
    """The inputs of "ltx2/video.generate"."""

    height: int
    images: NotRequired[list[Media]]
    negativePrompt: NotRequired[str]
    prompt: str
    width: int


class Ltx2VideoGenerateParams(TypedDict, total=False):
    """The params of "ltx2/video.generate"; an absent key takes the default."""

    cfgScale: float
    fps: int
    imageStrength: float
    length: int
    sampler: Literal["euler"]
    scheduler: Literal["ltx2"]
    seed: int
    steps: int


class Ltx2VideoGenerateComponents(TypedDict, total=False):
    """The components of "ltx2/video.generate"; an absent key takes the default."""

    audioVae: Component
    diffusionModel: ComponentWithLoras
    embeddingsConnectors: Component
    llm: Component
    vae: Component


class Ltx2VideoGenerateResult(Result):
    """The result of "ltx2/video.generate", with `formats.video` other than `png`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class Ltx2VideoGenerateFramesResult(Result):
    """The result of "ltx2/video.generate", with `formats.video` set to `png`."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class MinimaxH3Fl2vaVideoGenerateInputs(TypedDict):
    """The inputs of "minimax_h3_fl2va/video.generate"."""

    height: int
    images: NotRequired[list[Media]]
    prompt: str
    width: int


class MinimaxH3Fl2vaVideoGenerateParams(TypedDict, total=False):
    """The params of "minimax_h3_fl2va/video.generate"; an absent key takes the default."""

    cfgScale: float
    fps: int
    length: int
    sampler: Literal["res_multistep", "euler"]
    scheduler: Literal["beta", "simple"]
    seed: int
    steps: int


class MinimaxH3Fl2vaVideoGenerateComponents(TypedDict, total=False):
    """The components of "minimax_h3_fl2va/video.generate"; an absent key takes the default."""

    audioVae: Component
    diffusionModel: ComponentWithLoras
    llm: ComponentWithLoras
    vae: Component


class MinimaxH3Fl2vaVideoGenerateResult(Result):
    """The result of "minimax_h3_fl2va/video.generate", with `formats.video` other than `png`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class MinimaxH3Fl2vaVideoGenerateFramesResult(Result):
    """The result of "minimax_h3_fl2va/video.generate", with `formats.video` set to `png`."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class MinimaxH3ImageImageEditInputs(TypedDict):
    """The inputs of "minimax_h3_image/image.edit"."""

    height: int
    images: list[Media]
    prompt: str
    width: int


class MinimaxH3ImageImageEditParams(TypedDict, total=False):
    """The params of "minimax_h3_image/image.edit"; an absent key takes the default."""

    cfgScale: float
    sampler: Literal["euler"]
    scheduler: Literal["simple"]
    seed: int
    steps: int


class MinimaxH3ImageImageEditComponents(TypedDict, total=False):
    """The components of "minimax_h3_image/image.edit"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class MinimaxH3ImageImageEditResult(Result):
    """The result of "minimax_h3_image/image.edit"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class MinimaxH3Ref2vaAudioGenerateInputs(TypedDict):
    """The inputs of "minimax_h3_ref2va/audio.generate"."""

    audios: NotRequired[list[Media]]
    height: int
    images: NotRequired[list[Media]]
    prompt: str
    width: int


class MinimaxH3Ref2vaAudioGenerateParams(TypedDict, total=False):
    """The params of "minimax_h3_ref2va/audio.generate"; an absent key takes the default."""

    cfgScale: float
    length: int
    refImageSize: Literal["match", "max"]
    sampler: Literal["res_multistep"]
    scheduler: Literal["beta"]
    seed: int
    steps: int


class MinimaxH3Ref2vaAudioGenerateComponents(TypedDict, total=False):
    """The components of "minimax_h3_ref2va/audio.generate"; an absent key takes the default."""

    audioVae: Component
    diffusionModel: Component
    llm: Component
    vae: Component


class MinimaxH3Ref2vaAudioGenerateResult(Result):
    """The result of "minimax_h3_ref2va/audio.generate"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class MinimaxH3Ref2vaImageGenerateInputs(TypedDict):
    """The inputs of "minimax_h3_ref2va/image.generate"."""

    height: int
    images: list[Media]
    prompt: str
    width: int


class MinimaxH3Ref2vaImageGenerateParams(TypedDict, total=False):
    """The params of "minimax_h3_ref2va/image.generate"; an absent key takes the default."""

    cfgScale: float
    frameIndex: int
    length: int
    refImageSize: Literal["match", "max"]
    sampler: Literal["res_multistep"]
    scheduler: Literal["beta"]
    seed: int
    steps: int


class MinimaxH3Ref2vaImageGenerateComponents(TypedDict, total=False):
    """The components of "minimax_h3_ref2va/image.generate"; an absent key takes the default."""

    audioVae: Component
    diffusionModel: Component
    llm: Component
    vae: Component


class MinimaxH3Ref2vaImageGenerateResult(Result):
    """The result of "minimax_h3_ref2va/image.generate"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class MinimaxH3Ref2vaVideoGenerateInputs(TypedDict):
    """The inputs of "minimax_h3_ref2va/video.generate"."""

    audios: NotRequired[list[Media]]
    guideAudios: NotRequired[list[GuideMedia]]
    guideImages: NotRequired[list[GuideMedia]]
    height: int
    images: NotRequired[list[Media]]
    prompt: str
    videos: NotRequired[list[IntegerFpsVideoInput]]
    width: int


class MinimaxH3Ref2vaVideoGenerateParams(TypedDict, total=False):
    """The params of "minimax_h3_ref2va/video.generate"; an absent key takes the default."""

    cfgScale: float
    fps: int
    length: int
    refImageSize: Literal["match", "max"]
    sampler: Literal["res_multistep", "euler"]
    scheduler: Literal["beta", "simple"]
    seed: int
    steps: int


class MinimaxH3Ref2vaVideoGenerateComponents(TypedDict, total=False):
    """The components of "minimax_h3_ref2va/video.generate"; an absent key takes the default."""

    audioVae: Component
    diffusionModel: ComponentWithLoras
    llm: ComponentWithLoras
    vae: Component


class MinimaxH3Ref2vaVideoGenerateResult(Result):
    """The result of "minimax_h3_ref2va/video.generate", with `formats.video` other than `png`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class MinimaxH3Ref2vaVideoGenerateFramesResult(Result):
    """The result of "minimax_h3_ref2va/video.generate", with `formats.video` set to `png`."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class MinimaxMusic3AudioGenerateInputs(TypedDict):
    """The inputs of "minimax_music3/audio.generate"."""

    lyrics: str
    prompt: str


class MinimaxMusic3AudioGenerateParams(TypedDict, total=False):
    """The params of "minimax_music3/audio.generate"; an absent key takes the default."""

    duration: float
    seed: int
    steps: int


class MinimaxMusic3AudioGenerateComponents(TypedDict, total=False):
    """The components of "minimax_music3/audio.generate"; an absent key takes the default."""

    conditionEncoder: Component
    conditionEncoderConfig: Component
    config: Component
    languageModelConfig: Component
    model: Component
    rvqDepthDecoder: Component
    rvqDepthDecoderConfig: Component
    tokenizer: Component
    tokenizerConfig: Component
    transformer: Component
    transformerConfig: Component
    vocoder: Component
    vocoderConfig: Component


class MinimaxMusic3AudioGenerateResult(Result):
    """The result of "minimax_music3/audio.generate"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class MossImageImageGenerateInputs(TypedDict):
    """The inputs of "moss_image/image.generate"."""

    height: int
    negativePrompt: NotRequired[str]
    prompt: str
    width: int


class MossImageImageGenerateParams(TypedDict, total=False):
    """The params of "moss_image/image.generate"; an absent key takes the default."""

    cfgScale: float
    sampler: Literal["er_sde"]
    scheduler: Literal["simple"]
    seed: int
    steps: int


class MossImageImageGenerateComponents(TypedDict, total=False):
    """The components of "moss_image/image.generate"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    tokenizer: Component
    vae: Component


class MossImageImageGenerateResult(Result):
    """The result of "moss_image/image.generate"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class MossSoundeffectAudioGenerateInputs(TypedDict):
    """The inputs of "moss_soundeffect/audio.generate"."""

    negativePrompt: NotRequired[str]
    prompt: str


class MossSoundeffectAudioGenerateParams(TypedDict, total=False):
    """The params of "moss_soundeffect/audio.generate"; an absent key takes the default."""

    cfgScale: float
    duration: float
    seed: int
    steps: int


class MossSoundeffectAudioGenerateComponents(TypedDict, total=False):
    """The components of "moss_soundeffect/audio.generate"; an absent key takes the default."""

    model: Component


class MossSoundeffectAudioGenerateResult(Result):
    """The result of "moss_soundeffect/audio.generate"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class Qwen3TtsAudioSpeechInputs(TypedDict):
    """The inputs of "qwen3_tts/audio.speech"."""

    audios: list[Media]
    prompt: str
    referenceText: NotRequired[str]


class Qwen3TtsAudioSpeechParams(TypedDict, total=False):
    """The params of "qwen3_tts/audio.speech"; an absent key takes the default."""

    language: Literal["auto", "zh", "en", "ja", "ko", "de", "fr", "ru", "pt", "es", "it"]
    maxTokens: int
    seed: int


class Qwen3TtsAudioSpeechComponents(TypedDict, total=False):
    """The components of "qwen3_tts/audio.speech"; an absent key takes the default."""

    asr: Component
    model: Component


class Qwen3TtsAudioSpeechResult(Result):
    """The result of "qwen3_tts/audio.speech"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class Qwen3TtsDesignAudioSpeechInputs(TypedDict):
    """The inputs of "qwen3_tts_design/audio.speech"."""

    instruct: str
    prompt: str


class Qwen3TtsDesignAudioSpeechParams(TypedDict, total=False):
    """The params of "qwen3_tts_design/audio.speech"; an absent key takes the default."""

    language: Literal["auto", "zh", "en", "ja", "ko", "de", "fr", "ru", "pt", "es", "it"]
    maxTokens: int
    seed: int


class Qwen3TtsDesignAudioSpeechComponents(TypedDict, total=False):
    """The components of "qwen3_tts_design/audio.speech"; an absent key takes the default."""

    model: Component


class Qwen3TtsDesignAudioSpeechResult(Result):
    """The result of "qwen3_tts_design/audio.speech"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class QwenImageImageEditInputs(TypedDict):
    """The inputs of "qwen_image/image.edit"."""

    height: int
    images: list[Media]
    negativePrompt: NotRequired[str]
    prompt: str
    width: int


class QwenImageImageEditParams(TypedDict, total=False):
    """The params of "qwen_image/image.edit"; an absent key takes the default."""

    cfgScale: float
    sampler: Literal["euler"]
    scheduler: Literal["simple"]
    seed: int
    steps: int


class QwenImageImageEditComponents(TypedDict, total=False):
    """The components of "qwen_image/image.edit"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class QwenImageImageEditResult(Result):
    """The result of "qwen_image/image.edit"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class QwenImageImageGenerateInputs(TypedDict):
    """The inputs of "qwen_image/image.generate"."""

    height: int
    negativePrompt: NotRequired[str]
    prompt: str
    width: int


class QwenImageImageGenerateParams(TypedDict, total=False):
    """The params of "qwen_image/image.generate"; an absent key takes the default."""

    cfgScale: float
    sampler: Literal["euler"]
    scheduler: Literal["simple"]
    seed: int
    steps: int


class QwenImageImageGenerateComponents(TypedDict, total=False):
    """The components of "qwen_image/image.generate"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class QwenImageImageGenerateResult(Result):
    """The result of "qwen_image/image.generate"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class RelayVsrVideoUpscaleInputs(TypedDict):
    """The inputs of "relay_vsr/video.upscale"."""

    videos: list[VideoInput]


class RelayVsrVideoUpscaleParams(TypedDict, total=False):
    """The params of "relay_vsr/video.upscale"; an absent key takes the default."""

    scale: int
    seed: int
    windowSize: int


class RelayVsrVideoUpscaleComponents(TypedDict, total=False):
    """The components of "relay_vsr/video.upscale"; an absent key takes the default."""

    diffusionModel: Component
    vae: Component


class RelayVsrVideoUpscaleResult(Result):
    """The result of "relay_vsr/video.upscale", with `formats.video` other than `png`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class RelayVsrVideoUpscaleFramesResult(Result):
    """The result of "relay_vsr/video.upscale", with `formats.video` set to `png`."""

    @property
    def audio(self) -> Audio | None:
        return cast(Audio | None, self.get("audio"))

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class Seedvr2VideoUpscaleInputs(TypedDict):
    """The inputs of "seedvr2/video.upscale"."""

    videos: list[VideoInput]


class Seedvr2VideoUpscaleParams(TypedDict, total=False):
    """The params of "seedvr2/video.upscale"; an absent key takes the default."""

    resolution: int
    seed: int
    temporalChunkSize: int


class Seedvr2VideoUpscaleComponents(TypedDict, total=False):
    """The components of "seedvr2/video.upscale"; an absent key takes the default."""

    diffusionModel: Component
    vae: Component


class Seedvr2VideoUpscaleResult(Result):
    """The result of "seedvr2/video.upscale", with `formats.video` other than `png`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class Seedvr2VideoUpscaleFramesResult(Result):
    """The result of "seedvr2/video.upscale", with `formats.video` set to `png`."""

    @property
    def audio(self) -> Audio | None:
        return cast(Audio | None, self.get("audio"))

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class StableAudioAudioGenerateInputs(TypedDict):
    """The inputs of "stable_audio/audio.generate"."""

    negativePrompt: NotRequired[str]
    prompt: str


class StableAudioAudioGenerateParams(TypedDict, total=False):
    """The params of "stable_audio/audio.generate"; an absent key takes the default."""

    cfgScale: float
    duration: float
    seed: int
    steps: int


class StableAudioAudioGenerateComponents(TypedDict, total=False):
    """The components of "stable_audio/audio.generate"; an absent key takes the default."""

    model: Component


class StableAudioAudioGenerateResult(Result):
    """The result of "stable_audio/audio.generate"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class Voxcpm2AudioSpeechInputs(TypedDict):
    """The inputs of "voxcpm2/audio.speech"."""

    audios: NotRequired[list[Media]]
    instruct: NotRequired[str]
    prompt: str
    referenceText: NotRequired[str]


class Voxcpm2AudioSpeechParams(TypedDict, total=False):
    """The params of "voxcpm2/audio.speech"; an absent key takes the default."""

    cfgScale: float
    maxTokens: int
    seed: int
    steps: int


class Voxcpm2AudioSpeechComponents(TypedDict, total=False):
    """The components of "voxcpm2/audio.speech"; an absent key takes the default."""

    model: Component


class Voxcpm2AudioSpeechResult(Result):
    """The result of "voxcpm2/audio.speech"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class Yue2AudioGenerateInputs(TypedDict):
    """The inputs of "yue2/audio.generate"."""

    lyrics: str
    prompt: str


class Yue2AudioGenerateParams(TypedDict, total=False):
    """The params of "yue2/audio.generate"; an absent key takes the default."""

    bpm: int
    maxDuration: float
    mode: Literal["full", "melody"]
    seed: int


class Yue2AudioGenerateComponents(TypedDict, total=False):
    """The components of "yue2/audio.generate"; an absent key takes the default."""

    generationConfig: Component
    model: Component
    modelConfig: Component
    tokenizer: Component
    vae: Component
    vaeConfig: Component


class Yue2AudioGenerateResult(Result):
    """The result of "yue2/audio.generate"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class ZImageImageGenerateInputs(TypedDict):
    """The inputs of "z_image/image.generate"."""

    height: int
    prompt: str
    width: int


class ZImageImageGenerateParams(TypedDict, total=False):
    """The params of "z_image/image.generate"; an absent key takes the default."""

    cfgScale: float
    sampler: Literal["res_multistep"]
    scheduler: Literal["simple"]
    seed: int
    steps: int


class ZImageImageGenerateComponents(TypedDict, total=False):
    """The components of "z_image/image.generate"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class ZImageImageGenerateResult(Result):
    """The result of "z_image/image.generate"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class Zonos2AudioSpeechInputs(TypedDict):
    """The inputs of "zonos2/audio.speech"."""

    audios: list[Media]
    prompt: str


class Zonos2AudioSpeechParams(TypedDict, total=False):
    """The params of "zonos2/audio.speech"; an absent key takes the default."""

    accurateMode: bool
    cleanSpeakerBackground: bool
    maxTokens: int
    repetitionPenalty: float
    seed: int


class Zonos2AudioSpeechComponents(TypedDict, total=False):
    """The components of "zonos2/audio.speech"; an absent key takes the default."""

    dac: Component
    model: Component
    speakerEncoder: Component


class Zonos2AudioSpeechResult(Result):
    """The result of "zonos2/audio.speech"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class Zonos3AudioSpeechInputs(TypedDict):
    """The inputs of "zonos3/audio.speech"."""

    audios: NotRequired[list[Media]]
    prompt: str


class Zonos3AudioSpeechParams(TypedDict, total=False):
    """The params of "zonos3/audio.speech"; an absent key takes the default."""

    cfgScale: float
    language: Literal["en_us", "en_gb", "fr_fr", "de", "es", "it", "pt_br", "ja", "cmn", "ko"]
    maxTokens: int
    seed: int


class Zonos3AudioSpeechComponents(TypedDict, total=False):
    """The components of "zonos3/audio.speech"; an absent key takes the default."""

    decoder: Component
    model: Component
    speakerEncoder: Component


class Zonos3AudioSpeechResult(Result):
    """The result of "zonos3/audio.speech"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


RESULTS: dict[str, tuple[type[Result], type[Result] | None]] = {
    "ace_step/audio.generate": (AceStepAudioGenerateResult, None),
    "anima/image.generate": (AnimaImageGenerateResult, None),
    "fibo2/image.edit": (Fibo2ImageEditResult, None),
    "fibo2/image.generate": (Fibo2ImageGenerateResult, None),
    "fish_drama3/audio.speech": (FishDrama3AudioSpeechResult, None),
    "flux3/image.edit": (Flux3ImageEditResult, None),
    "flux3/image.generate": (Flux3ImageGenerateResult, None),
    "ideogram4/image.generate": (Ideogram4ImageGenerateResult, None),
    "irodori_tts/audio.speech": (IrodoriTtsAudioSpeechResult, None),
    "kandinsky_imagesr/image.upscale": (KandinskyImagesrImageUpscaleResult, None),
    "krea2/image.generate": (Krea2ImageGenerateResult, None),
    "ltx2/video.generate": (Ltx2VideoGenerateResult, Ltx2VideoGenerateFramesResult),
    "minimax_h3_fl2va/video.generate": (MinimaxH3Fl2vaVideoGenerateResult, MinimaxH3Fl2vaVideoGenerateFramesResult),
    "minimax_h3_image/image.edit": (MinimaxH3ImageImageEditResult, None),
    "minimax_h3_ref2va/audio.generate": (MinimaxH3Ref2vaAudioGenerateResult, None),
    "minimax_h3_ref2va/image.generate": (MinimaxH3Ref2vaImageGenerateResult, None),
    "minimax_h3_ref2va/video.generate": (MinimaxH3Ref2vaVideoGenerateResult, MinimaxH3Ref2vaVideoGenerateFramesResult),
    "minimax_music3/audio.generate": (MinimaxMusic3AudioGenerateResult, None),
    "moss_image/image.generate": (MossImageImageGenerateResult, None),
    "moss_soundeffect/audio.generate": (MossSoundeffectAudioGenerateResult, None),
    "qwen3_tts/audio.speech": (Qwen3TtsAudioSpeechResult, None),
    "qwen3_tts_design/audio.speech": (Qwen3TtsDesignAudioSpeechResult, None),
    "qwen_image/image.edit": (QwenImageImageEditResult, None),
    "qwen_image/image.generate": (QwenImageImageGenerateResult, None),
    "relay_vsr/video.upscale": (RelayVsrVideoUpscaleResult, RelayVsrVideoUpscaleFramesResult),
    "seedvr2/video.upscale": (Seedvr2VideoUpscaleResult, Seedvr2VideoUpscaleFramesResult),
    "stable_audio/audio.generate": (StableAudioAudioGenerateResult, None),
    "voxcpm2/audio.speech": (Voxcpm2AudioSpeechResult, None),
    "yue2/audio.generate": (Yue2AudioGenerateResult, None),
    "z_image/image.generate": (ZImageImageGenerateResult, None),
    "zonos2/audio.speech": (Zonos2AudioSpeechResult, None),
    "zonos3/audio.speech": (Zonos3AudioSpeechResult, None),
}
"""The result class of each kind, and of its frames when `formats.video` is `png`."""


class SyncKinds:
    @overload
    def generate(self, kind: Literal["ace_step/audio.generate"], *, inputs: AceStepAudioGenerateInputs, params: AceStepAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: AceStepAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> AceStepAudioGenerateResult: ...

    @overload
    def generate(self, kind: Literal["anima/image.generate"], *, inputs: AnimaImageGenerateInputs, params: AnimaImageGenerateParams | None = None, components: AnimaImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> AnimaImageGenerateResult: ...

    @overload
    def generate(self, kind: Literal["fibo2/image.edit"], *, inputs: Fibo2ImageEditInputs, params: Fibo2ImageEditParams | None = None, components: Fibo2ImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Fibo2ImageEditResult: ...

    @overload
    def generate(self, kind: Literal["fibo2/image.generate"], *, inputs: Fibo2ImageGenerateInputs, params: Fibo2ImageGenerateParams | None = None, components: Fibo2ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Fibo2ImageGenerateResult: ...

    @overload
    def generate(self, kind: Literal["fish_drama3/audio.speech"], *, inputs: FishDrama3AudioSpeechInputs, params: FishDrama3AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: FishDrama3AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> FishDrama3AudioSpeechResult: ...

    @overload
    def generate(self, kind: Literal["flux3/image.edit"], *, inputs: Flux3ImageEditInputs, params: Flux3ImageEditParams | None = None, components: Flux3ImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Flux3ImageEditResult: ...

    @overload
    def generate(self, kind: Literal["flux3/image.generate"], *, inputs: Flux3ImageGenerateInputs, params: Flux3ImageGenerateParams | None = None, components: Flux3ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Flux3ImageGenerateResult: ...

    @overload
    def generate(self, kind: Literal["ideogram4/image.generate"], *, inputs: Ideogram4ImageGenerateInputs, params: Ideogram4ImageGenerateParams | None = None, components: Ideogram4ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ideogram4ImageGenerateResult: ...

    @overload
    def generate(self, kind: Literal["irodori_tts/audio.speech"], *, inputs: IrodoriTtsAudioSpeechInputs, params: IrodoriTtsAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: IrodoriTtsAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> IrodoriTtsAudioSpeechResult: ...

    @overload
    def generate(self, kind: Literal["kandinsky_imagesr/image.upscale"], *, inputs: KandinskyImagesrImageUpscaleInputs, params: KandinskyImagesrImageUpscaleParams | None = None, components: KandinskyImagesrImageUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> KandinskyImagesrImageUpscaleResult: ...

    @overload
    def generate(self, kind: Literal["krea2/image.generate"], *, inputs: Krea2ImageGenerateInputs, params: Krea2ImageGenerateParams | None = None, components: Krea2ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Krea2ImageGenerateResult: ...

    @overload
    def generate(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFrameFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateFramesResult: ...

    @overload
    def generate(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFormats | None = None, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateResult: ...

    @overload
    def generate(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFormats | VideoFrameFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateResult | Ltx2VideoGenerateFramesResult: ...

    @overload
    def generate(self, kind: Literal["minimax_h3_fl2va/video.generate"], *, inputs: MinimaxH3Fl2vaVideoGenerateInputs, params: MinimaxH3Fl2vaVideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3Fl2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Fl2vaVideoGenerateFramesResult: ...

    @overload
    def generate(self, kind: Literal["minimax_h3_fl2va/video.generate"], *, inputs: MinimaxH3Fl2vaVideoGenerateInputs, params: MinimaxH3Fl2vaVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3Fl2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Fl2vaVideoGenerateResult: ...

    @overload
    def generate(self, kind: Literal["minimax_h3_fl2va/video.generate"], *, inputs: MinimaxH3Fl2vaVideoGenerateInputs, params: MinimaxH3Fl2vaVideoGenerateParams | None = None, formats: VideoFormats | VideoFrameFormats, components: MinimaxH3Fl2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Fl2vaVideoGenerateResult | MinimaxH3Fl2vaVideoGenerateFramesResult: ...

    @overload
    def generate(self, kind: Literal["minimax_h3_image/image.edit"], *, inputs: MinimaxH3ImageImageEditInputs, params: MinimaxH3ImageImageEditParams | None = None, components: MinimaxH3ImageImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3ImageImageEditResult: ...

    @overload
    def generate(self, kind: Literal["minimax_h3_ref2va/audio.generate"], *, inputs: MinimaxH3Ref2vaAudioGenerateInputs, params: MinimaxH3Ref2vaAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: MinimaxH3Ref2vaAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaAudioGenerateResult: ...

    @overload
    def generate(self, kind: Literal["minimax_h3_ref2va/image.generate"], *, inputs: MinimaxH3Ref2vaImageGenerateInputs, params: MinimaxH3Ref2vaImageGenerateParams | None = None, components: MinimaxH3Ref2vaImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaImageGenerateResult: ...

    @overload
    def generate(self, kind: Literal["minimax_h3_ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateFramesResult: ...

    @overload
    def generate(self, kind: Literal["minimax_h3_ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateResult: ...

    @overload
    def generate(self, kind: Literal["minimax_h3_ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFormats | VideoFrameFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateResult | MinimaxH3Ref2vaVideoGenerateFramesResult: ...

    @overload
    def generate(self, kind: Literal["minimax_music3/audio.generate"], *, inputs: MinimaxMusic3AudioGenerateInputs, params: MinimaxMusic3AudioGenerateParams | None = None, formats: AudioFormats | None = None, components: MinimaxMusic3AudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxMusic3AudioGenerateResult: ...

    @overload
    def generate(self, kind: Literal["moss_image/image.generate"], *, inputs: MossImageImageGenerateInputs, params: MossImageImageGenerateParams | None = None, components: MossImageImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MossImageImageGenerateResult: ...

    @overload
    def generate(self, kind: Literal["moss_soundeffect/audio.generate"], *, inputs: MossSoundeffectAudioGenerateInputs, params: MossSoundeffectAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: MossSoundeffectAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MossSoundeffectAudioGenerateResult: ...

    @overload
    def generate(self, kind: Literal["qwen3_tts/audio.speech"], *, inputs: Qwen3TtsAudioSpeechInputs, params: Qwen3TtsAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Qwen3TtsAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Qwen3TtsAudioSpeechResult: ...

    @overload
    def generate(self, kind: Literal["qwen3_tts_design/audio.speech"], *, inputs: Qwen3TtsDesignAudioSpeechInputs, params: Qwen3TtsDesignAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Qwen3TtsDesignAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Qwen3TtsDesignAudioSpeechResult: ...

    @overload
    def generate(self, kind: Literal["qwen_image/image.edit"], *, inputs: QwenImageImageEditInputs, params: QwenImageImageEditParams | None = None, components: QwenImageImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> QwenImageImageEditResult: ...

    @overload
    def generate(self, kind: Literal["qwen_image/image.generate"], *, inputs: QwenImageImageGenerateInputs, params: QwenImageImageGenerateParams | None = None, components: QwenImageImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> QwenImageImageGenerateResult: ...

    @overload
    def generate(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFrameFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleFramesResult: ...

    @overload
    def generate(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFormats | None = None, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleResult: ...

    @overload
    def generate(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFormats | VideoFrameFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleResult | RelayVsrVideoUpscaleFramesResult: ...

    @overload
    def generate(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFrameFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleFramesResult: ...

    @overload
    def generate(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFormats | None = None, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleResult: ...

    @overload
    def generate(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFormats | VideoFrameFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleResult | Seedvr2VideoUpscaleFramesResult: ...

    @overload
    def generate(self, kind: Literal["stable_audio/audio.generate"], *, inputs: StableAudioAudioGenerateInputs, params: StableAudioAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: StableAudioAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> StableAudioAudioGenerateResult: ...

    @overload
    def generate(self, kind: Literal["voxcpm2/audio.speech"], *, inputs: Voxcpm2AudioSpeechInputs, params: Voxcpm2AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Voxcpm2AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Voxcpm2AudioSpeechResult: ...

    @overload
    def generate(self, kind: Literal["yue2/audio.generate"], *, inputs: Yue2AudioGenerateInputs, params: Yue2AudioGenerateParams | None = None, formats: AudioFormats | None = None, components: Yue2AudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Yue2AudioGenerateResult: ...

    @overload
    def generate(self, kind: Literal["z_image/image.generate"], *, inputs: ZImageImageGenerateInputs, params: ZImageImageGenerateParams | None = None, components: ZImageImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> ZImageImageGenerateResult: ...

    @overload
    def generate(self, kind: Literal["zonos2/audio.speech"], *, inputs: Zonos2AudioSpeechInputs, params: Zonos2AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Zonos2AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Zonos2AudioSpeechResult: ...

    @overload
    def generate(self, kind: Literal["zonos3/audio.speech"], *, inputs: Zonos3AudioSpeechInputs, params: Zonos3AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Zonos3AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Zonos3AudioSpeechResult: ...

    def generate(self, kind: str, *, inputs: Mapping[str, Any], params: Mapping[str, Any] | None = None, formats: Mapping[str, Any] | None = None, components: Mapping[str, Any] | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Any:
        """Runs a job and waits for it. `inputs`, `params`, `formats` and `components` take the keys of
        the request JSON; a media input is a file path. `on_progress` receives each `Progress` and
        `on_log` each `LogRecord`, on the thread that reads the session. `id` is the job ID, a random
        UUID by default. An interrupt while waiting cancels the job."""
        return self._generate(kind, inputs=inputs, params=params, formats=formats, components=components, id=id, on_progress=on_progress, on_log=on_log)

    @overload
    def submit(self, kind: Literal["ace_step/audio.generate"], *, inputs: AceStepAudioGenerateInputs, params: AceStepAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: AceStepAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[AceStepAudioGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["anima/image.generate"], *, inputs: AnimaImageGenerateInputs, params: AnimaImageGenerateParams | None = None, components: AnimaImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[AnimaImageGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["fibo2/image.edit"], *, inputs: Fibo2ImageEditInputs, params: Fibo2ImageEditParams | None = None, components: Fibo2ImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Fibo2ImageEditResult]: ...

    @overload
    def submit(self, kind: Literal["fibo2/image.generate"], *, inputs: Fibo2ImageGenerateInputs, params: Fibo2ImageGenerateParams | None = None, components: Fibo2ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Fibo2ImageGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["fish_drama3/audio.speech"], *, inputs: FishDrama3AudioSpeechInputs, params: FishDrama3AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: FishDrama3AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[FishDrama3AudioSpeechResult]: ...

    @overload
    def submit(self, kind: Literal["flux3/image.edit"], *, inputs: Flux3ImageEditInputs, params: Flux3ImageEditParams | None = None, components: Flux3ImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Flux3ImageEditResult]: ...

    @overload
    def submit(self, kind: Literal["flux3/image.generate"], *, inputs: Flux3ImageGenerateInputs, params: Flux3ImageGenerateParams | None = None, components: Flux3ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Flux3ImageGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["ideogram4/image.generate"], *, inputs: Ideogram4ImageGenerateInputs, params: Ideogram4ImageGenerateParams | None = None, components: Ideogram4ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ideogram4ImageGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["irodori_tts/audio.speech"], *, inputs: IrodoriTtsAudioSpeechInputs, params: IrodoriTtsAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: IrodoriTtsAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[IrodoriTtsAudioSpeechResult]: ...

    @overload
    def submit(self, kind: Literal["kandinsky_imagesr/image.upscale"], *, inputs: KandinskyImagesrImageUpscaleInputs, params: KandinskyImagesrImageUpscaleParams | None = None, components: KandinskyImagesrImageUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[KandinskyImagesrImageUpscaleResult]: ...

    @overload
    def submit(self, kind: Literal["krea2/image.generate"], *, inputs: Krea2ImageGenerateInputs, params: Krea2ImageGenerateParams | None = None, components: Krea2ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Krea2ImageGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFrameFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ltx2VideoGenerateFramesResult]: ...

    @overload
    def submit(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFormats | None = None, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ltx2VideoGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFormats | VideoFrameFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ltx2VideoGenerateResult | Ltx2VideoGenerateFramesResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3_fl2va/video.generate"], *, inputs: MinimaxH3Fl2vaVideoGenerateInputs, params: MinimaxH3Fl2vaVideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3Fl2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Fl2vaVideoGenerateFramesResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3_fl2va/video.generate"], *, inputs: MinimaxH3Fl2vaVideoGenerateInputs, params: MinimaxH3Fl2vaVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3Fl2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Fl2vaVideoGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3_fl2va/video.generate"], *, inputs: MinimaxH3Fl2vaVideoGenerateInputs, params: MinimaxH3Fl2vaVideoGenerateParams | None = None, formats: VideoFormats | VideoFrameFormats, components: MinimaxH3Fl2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Fl2vaVideoGenerateResult | MinimaxH3Fl2vaVideoGenerateFramesResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3_image/image.edit"], *, inputs: MinimaxH3ImageImageEditInputs, params: MinimaxH3ImageImageEditParams | None = None, components: MinimaxH3ImageImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3ImageImageEditResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3_ref2va/audio.generate"], *, inputs: MinimaxH3Ref2vaAudioGenerateInputs, params: MinimaxH3Ref2vaAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: MinimaxH3Ref2vaAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Ref2vaAudioGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3_ref2va/image.generate"], *, inputs: MinimaxH3Ref2vaImageGenerateInputs, params: MinimaxH3Ref2vaImageGenerateParams | None = None, components: MinimaxH3Ref2vaImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Ref2vaImageGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3_ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Ref2vaVideoGenerateFramesResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3_ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Ref2vaVideoGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3_ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFormats | VideoFrameFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Ref2vaVideoGenerateResult | MinimaxH3Ref2vaVideoGenerateFramesResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_music3/audio.generate"], *, inputs: MinimaxMusic3AudioGenerateInputs, params: MinimaxMusic3AudioGenerateParams | None = None, formats: AudioFormats | None = None, components: MinimaxMusic3AudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxMusic3AudioGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["moss_image/image.generate"], *, inputs: MossImageImageGenerateInputs, params: MossImageImageGenerateParams | None = None, components: MossImageImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MossImageImageGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["moss_soundeffect/audio.generate"], *, inputs: MossSoundeffectAudioGenerateInputs, params: MossSoundeffectAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: MossSoundeffectAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MossSoundeffectAudioGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["qwen3_tts/audio.speech"], *, inputs: Qwen3TtsAudioSpeechInputs, params: Qwen3TtsAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Qwen3TtsAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Qwen3TtsAudioSpeechResult]: ...

    @overload
    def submit(self, kind: Literal["qwen3_tts_design/audio.speech"], *, inputs: Qwen3TtsDesignAudioSpeechInputs, params: Qwen3TtsDesignAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Qwen3TtsDesignAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Qwen3TtsDesignAudioSpeechResult]: ...

    @overload
    def submit(self, kind: Literal["qwen_image/image.edit"], *, inputs: QwenImageImageEditInputs, params: QwenImageImageEditParams | None = None, components: QwenImageImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[QwenImageImageEditResult]: ...

    @overload
    def submit(self, kind: Literal["qwen_image/image.generate"], *, inputs: QwenImageImageGenerateInputs, params: QwenImageImageGenerateParams | None = None, components: QwenImageImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[QwenImageImageGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFrameFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RelayVsrVideoUpscaleFramesResult]: ...

    @overload
    def submit(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFormats | None = None, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RelayVsrVideoUpscaleResult]: ...

    @overload
    def submit(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFormats | VideoFrameFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RelayVsrVideoUpscaleResult | RelayVsrVideoUpscaleFramesResult]: ...

    @overload
    def submit(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFrameFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Seedvr2VideoUpscaleFramesResult]: ...

    @overload
    def submit(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFormats | None = None, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Seedvr2VideoUpscaleResult]: ...

    @overload
    def submit(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFormats | VideoFrameFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Seedvr2VideoUpscaleResult | Seedvr2VideoUpscaleFramesResult]: ...

    @overload
    def submit(self, kind: Literal["stable_audio/audio.generate"], *, inputs: StableAudioAudioGenerateInputs, params: StableAudioAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: StableAudioAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[StableAudioAudioGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["voxcpm2/audio.speech"], *, inputs: Voxcpm2AudioSpeechInputs, params: Voxcpm2AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Voxcpm2AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Voxcpm2AudioSpeechResult]: ...

    @overload
    def submit(self, kind: Literal["yue2/audio.generate"], *, inputs: Yue2AudioGenerateInputs, params: Yue2AudioGenerateParams | None = None, formats: AudioFormats | None = None, components: Yue2AudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Yue2AudioGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["z_image/image.generate"], *, inputs: ZImageImageGenerateInputs, params: ZImageImageGenerateParams | None = None, components: ZImageImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[ZImageImageGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["zonos2/audio.speech"], *, inputs: Zonos2AudioSpeechInputs, params: Zonos2AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Zonos2AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Zonos2AudioSpeechResult]: ...

    @overload
    def submit(self, kind: Literal["zonos3/audio.speech"], *, inputs: Zonos3AudioSpeechInputs, params: Zonos3AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Zonos3AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Zonos3AudioSpeechResult]: ...

    def submit(self, kind: str, *, inputs: Mapping[str, Any], params: Mapping[str, Any] | None = None, formats: Mapping[str, Any] | None = None, components: Mapping[str, Any] | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Any:
        """Submits a job and returns its `Job` at once. Takes the arguments of `generate`."""
        return self._submit(kind, inputs=inputs, params=params, formats=formats, components=components, id=id, on_progress=on_progress, on_log=on_log)

    def _generate(self, kind: str, *, inputs: Mapping[str, Any], params: Mapping[str, Any] | None = None, formats: Mapping[str, Any] | None = None, components: Mapping[str, Any] | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Any:
        raise NotImplementedError

    def _submit(self, kind: str, *, inputs: Mapping[str, Any], params: Mapping[str, Any] | None = None, formats: Mapping[str, Any] | None = None, components: Mapping[str, Any] | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Any:
        raise NotImplementedError


__all__ = [
    "AceStepAudioGenerateComponents",
    "AceStepAudioGenerateInputs",
    "AceStepAudioGenerateParams",
    "AceStepAudioGenerateResult",
    "AnimaImageGenerateComponents",
    "AnimaImageGenerateInputs",
    "AnimaImageGenerateParams",
    "AnimaImageGenerateResult",
    "AudioFormats",
    "Component",
    "ComponentWithLoras",
    "ErrorCode",
    "Family",
    "Fibo2ImageEditComponents",
    "Fibo2ImageEditInputs",
    "Fibo2ImageEditParams",
    "Fibo2ImageEditResult",
    "Fibo2ImageGenerateComponents",
    "Fibo2ImageGenerateInputs",
    "Fibo2ImageGenerateParams",
    "Fibo2ImageGenerateResult",
    "FishDrama3AudioSpeechComponents",
    "FishDrama3AudioSpeechInputs",
    "FishDrama3AudioSpeechParams",
    "FishDrama3AudioSpeechResult",
    "Flux3ImageEditComponents",
    "Flux3ImageEditInputs",
    "Flux3ImageEditParams",
    "Flux3ImageEditResult",
    "Flux3ImageGenerateComponents",
    "Flux3ImageGenerateInputs",
    "Flux3ImageGenerateParams",
    "Flux3ImageGenerateResult",
    "GuideMedia",
    "Ideogram4ImageGenerateComponents",
    "Ideogram4ImageGenerateInputs",
    "Ideogram4ImageGenerateParams",
    "Ideogram4ImageGenerateResult",
    "IntegerFpsVideoFrames",
    "IntegerFpsVideoInput",
    "IrodoriTtsAudioSpeechComponents",
    "IrodoriTtsAudioSpeechInputs",
    "IrodoriTtsAudioSpeechParams",
    "IrodoriTtsAudioSpeechResult",
    "KandinskyImagesrImageUpscaleComponents",
    "KandinskyImagesrImageUpscaleInputs",
    "KandinskyImagesrImageUpscaleParams",
    "KandinskyImagesrImageUpscaleResult",
    "Kind",
    "Krea2ImageGenerateComponents",
    "Krea2ImageGenerateInputs",
    "Krea2ImageGenerateParams",
    "Krea2ImageGenerateResult",
    "Lora",
    "Ltx2VideoGenerateComponents",
    "Ltx2VideoGenerateFramesResult",
    "Ltx2VideoGenerateInputs",
    "Ltx2VideoGenerateParams",
    "Ltx2VideoGenerateResult",
    "Media",
    "MinimaxH3Fl2vaVideoGenerateComponents",
    "MinimaxH3Fl2vaVideoGenerateFramesResult",
    "MinimaxH3Fl2vaVideoGenerateInputs",
    "MinimaxH3Fl2vaVideoGenerateParams",
    "MinimaxH3Fl2vaVideoGenerateResult",
    "MinimaxH3ImageImageEditComponents",
    "MinimaxH3ImageImageEditInputs",
    "MinimaxH3ImageImageEditParams",
    "MinimaxH3ImageImageEditResult",
    "MinimaxH3Ref2vaAudioGenerateComponents",
    "MinimaxH3Ref2vaAudioGenerateInputs",
    "MinimaxH3Ref2vaAudioGenerateParams",
    "MinimaxH3Ref2vaAudioGenerateResult",
    "MinimaxH3Ref2vaImageGenerateComponents",
    "MinimaxH3Ref2vaImageGenerateInputs",
    "MinimaxH3Ref2vaImageGenerateParams",
    "MinimaxH3Ref2vaImageGenerateResult",
    "MinimaxH3Ref2vaVideoGenerateComponents",
    "MinimaxH3Ref2vaVideoGenerateFramesResult",
    "MinimaxH3Ref2vaVideoGenerateInputs",
    "MinimaxH3Ref2vaVideoGenerateParams",
    "MinimaxH3Ref2vaVideoGenerateResult",
    "MinimaxMusic3AudioGenerateComponents",
    "MinimaxMusic3AudioGenerateInputs",
    "MinimaxMusic3AudioGenerateParams",
    "MinimaxMusic3AudioGenerateResult",
    "MossImageImageGenerateComponents",
    "MossImageImageGenerateInputs",
    "MossImageImageGenerateParams",
    "MossImageImageGenerateResult",
    "MossSoundeffectAudioGenerateComponents",
    "MossSoundeffectAudioGenerateInputs",
    "MossSoundeffectAudioGenerateParams",
    "MossSoundeffectAudioGenerateResult",
    "PathRef",
    "Qwen3TtsAudioSpeechComponents",
    "Qwen3TtsAudioSpeechInputs",
    "Qwen3TtsAudioSpeechParams",
    "Qwen3TtsAudioSpeechResult",
    "Qwen3TtsDesignAudioSpeechComponents",
    "Qwen3TtsDesignAudioSpeechInputs",
    "Qwen3TtsDesignAudioSpeechParams",
    "Qwen3TtsDesignAudioSpeechResult",
    "QwenImageImageEditComponents",
    "QwenImageImageEditInputs",
    "QwenImageImageEditParams",
    "QwenImageImageEditResult",
    "QwenImageImageGenerateComponents",
    "QwenImageImageGenerateInputs",
    "QwenImageImageGenerateParams",
    "QwenImageImageGenerateResult",
    "RelayVsrVideoUpscaleComponents",
    "RelayVsrVideoUpscaleFramesResult",
    "RelayVsrVideoUpscaleInputs",
    "RelayVsrVideoUpscaleParams",
    "RelayVsrVideoUpscaleResult",
    "Seedvr2VideoUpscaleComponents",
    "Seedvr2VideoUpscaleFramesResult",
    "Seedvr2VideoUpscaleInputs",
    "Seedvr2VideoUpscaleParams",
    "Seedvr2VideoUpscaleResult",
    "StableAudioAudioGenerateComponents",
    "StableAudioAudioGenerateInputs",
    "StableAudioAudioGenerateParams",
    "StableAudioAudioGenerateResult",
    "UploadRef",
    "VideoFormats",
    "VideoFrameFormats",
    "VideoFrames",
    "VideoInput",
    "Voxcpm2AudioSpeechComponents",
    "Voxcpm2AudioSpeechInputs",
    "Voxcpm2AudioSpeechParams",
    "Voxcpm2AudioSpeechResult",
    "Yue2AudioGenerateComponents",
    "Yue2AudioGenerateInputs",
    "Yue2AudioGenerateParams",
    "Yue2AudioGenerateResult",
    "ZImageImageGenerateComponents",
    "ZImageImageGenerateInputs",
    "ZImageImageGenerateParams",
    "ZImageImageGenerateResult",
    "Zonos2AudioSpeechComponents",
    "Zonos2AudioSpeechInputs",
    "Zonos2AudioSpeechParams",
    "Zonos2AudioSpeechResult",
    "Zonos3AudioSpeechComponents",
    "Zonos3AudioSpeechInputs",
    "Zonos3AudioSpeechParams",
    "Zonos3AudioSpeechResult",
]


class AsyncKinds:
    @overload
    async def generate(self, kind: Literal["ace_step/audio.generate"], *, inputs: AceStepAudioGenerateInputs, params: AceStepAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: AceStepAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> AceStepAudioGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["anima/image.generate"], *, inputs: AnimaImageGenerateInputs, params: AnimaImageGenerateParams | None = None, components: AnimaImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> AnimaImageGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["fibo2/image.edit"], *, inputs: Fibo2ImageEditInputs, params: Fibo2ImageEditParams | None = None, components: Fibo2ImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Fibo2ImageEditResult: ...

    @overload
    async def generate(self, kind: Literal["fibo2/image.generate"], *, inputs: Fibo2ImageGenerateInputs, params: Fibo2ImageGenerateParams | None = None, components: Fibo2ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Fibo2ImageGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["fish_drama3/audio.speech"], *, inputs: FishDrama3AudioSpeechInputs, params: FishDrama3AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: FishDrama3AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> FishDrama3AudioSpeechResult: ...

    @overload
    async def generate(self, kind: Literal["flux3/image.edit"], *, inputs: Flux3ImageEditInputs, params: Flux3ImageEditParams | None = None, components: Flux3ImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Flux3ImageEditResult: ...

    @overload
    async def generate(self, kind: Literal["flux3/image.generate"], *, inputs: Flux3ImageGenerateInputs, params: Flux3ImageGenerateParams | None = None, components: Flux3ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Flux3ImageGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["ideogram4/image.generate"], *, inputs: Ideogram4ImageGenerateInputs, params: Ideogram4ImageGenerateParams | None = None, components: Ideogram4ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ideogram4ImageGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["irodori_tts/audio.speech"], *, inputs: IrodoriTtsAudioSpeechInputs, params: IrodoriTtsAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: IrodoriTtsAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> IrodoriTtsAudioSpeechResult: ...

    @overload
    async def generate(self, kind: Literal["kandinsky_imagesr/image.upscale"], *, inputs: KandinskyImagesrImageUpscaleInputs, params: KandinskyImagesrImageUpscaleParams | None = None, components: KandinskyImagesrImageUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> KandinskyImagesrImageUpscaleResult: ...

    @overload
    async def generate(self, kind: Literal["krea2/image.generate"], *, inputs: Krea2ImageGenerateInputs, params: Krea2ImageGenerateParams | None = None, components: Krea2ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Krea2ImageGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFrameFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateFramesResult: ...

    @overload
    async def generate(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFormats | None = None, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFormats | VideoFrameFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateResult | Ltx2VideoGenerateFramesResult: ...

    @overload
    async def generate(self, kind: Literal["minimax_h3_fl2va/video.generate"], *, inputs: MinimaxH3Fl2vaVideoGenerateInputs, params: MinimaxH3Fl2vaVideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3Fl2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Fl2vaVideoGenerateFramesResult: ...

    @overload
    async def generate(self, kind: Literal["minimax_h3_fl2va/video.generate"], *, inputs: MinimaxH3Fl2vaVideoGenerateInputs, params: MinimaxH3Fl2vaVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3Fl2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Fl2vaVideoGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["minimax_h3_fl2va/video.generate"], *, inputs: MinimaxH3Fl2vaVideoGenerateInputs, params: MinimaxH3Fl2vaVideoGenerateParams | None = None, formats: VideoFormats | VideoFrameFormats, components: MinimaxH3Fl2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Fl2vaVideoGenerateResult | MinimaxH3Fl2vaVideoGenerateFramesResult: ...

    @overload
    async def generate(self, kind: Literal["minimax_h3_image/image.edit"], *, inputs: MinimaxH3ImageImageEditInputs, params: MinimaxH3ImageImageEditParams | None = None, components: MinimaxH3ImageImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3ImageImageEditResult: ...

    @overload
    async def generate(self, kind: Literal["minimax_h3_ref2va/audio.generate"], *, inputs: MinimaxH3Ref2vaAudioGenerateInputs, params: MinimaxH3Ref2vaAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: MinimaxH3Ref2vaAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaAudioGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["minimax_h3_ref2va/image.generate"], *, inputs: MinimaxH3Ref2vaImageGenerateInputs, params: MinimaxH3Ref2vaImageGenerateParams | None = None, components: MinimaxH3Ref2vaImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaImageGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["minimax_h3_ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateFramesResult: ...

    @overload
    async def generate(self, kind: Literal["minimax_h3_ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["minimax_h3_ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFormats | VideoFrameFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateResult | MinimaxH3Ref2vaVideoGenerateFramesResult: ...

    @overload
    async def generate(self, kind: Literal["minimax_music3/audio.generate"], *, inputs: MinimaxMusic3AudioGenerateInputs, params: MinimaxMusic3AudioGenerateParams | None = None, formats: AudioFormats | None = None, components: MinimaxMusic3AudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxMusic3AudioGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["moss_image/image.generate"], *, inputs: MossImageImageGenerateInputs, params: MossImageImageGenerateParams | None = None, components: MossImageImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MossImageImageGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["moss_soundeffect/audio.generate"], *, inputs: MossSoundeffectAudioGenerateInputs, params: MossSoundeffectAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: MossSoundeffectAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MossSoundeffectAudioGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["qwen3_tts/audio.speech"], *, inputs: Qwen3TtsAudioSpeechInputs, params: Qwen3TtsAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Qwen3TtsAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Qwen3TtsAudioSpeechResult: ...

    @overload
    async def generate(self, kind: Literal["qwen3_tts_design/audio.speech"], *, inputs: Qwen3TtsDesignAudioSpeechInputs, params: Qwen3TtsDesignAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Qwen3TtsDesignAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Qwen3TtsDesignAudioSpeechResult: ...

    @overload
    async def generate(self, kind: Literal["qwen_image/image.edit"], *, inputs: QwenImageImageEditInputs, params: QwenImageImageEditParams | None = None, components: QwenImageImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> QwenImageImageEditResult: ...

    @overload
    async def generate(self, kind: Literal["qwen_image/image.generate"], *, inputs: QwenImageImageGenerateInputs, params: QwenImageImageGenerateParams | None = None, components: QwenImageImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> QwenImageImageGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFrameFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleFramesResult: ...

    @overload
    async def generate(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFormats | None = None, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleResult: ...

    @overload
    async def generate(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFormats | VideoFrameFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleResult | RelayVsrVideoUpscaleFramesResult: ...

    @overload
    async def generate(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFrameFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleFramesResult: ...

    @overload
    async def generate(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFormats | None = None, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleResult: ...

    @overload
    async def generate(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFormats | VideoFrameFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleResult | Seedvr2VideoUpscaleFramesResult: ...

    @overload
    async def generate(self, kind: Literal["stable_audio/audio.generate"], *, inputs: StableAudioAudioGenerateInputs, params: StableAudioAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: StableAudioAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> StableAudioAudioGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["voxcpm2/audio.speech"], *, inputs: Voxcpm2AudioSpeechInputs, params: Voxcpm2AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Voxcpm2AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Voxcpm2AudioSpeechResult: ...

    @overload
    async def generate(self, kind: Literal["yue2/audio.generate"], *, inputs: Yue2AudioGenerateInputs, params: Yue2AudioGenerateParams | None = None, formats: AudioFormats | None = None, components: Yue2AudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Yue2AudioGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["z_image/image.generate"], *, inputs: ZImageImageGenerateInputs, params: ZImageImageGenerateParams | None = None, components: ZImageImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> ZImageImageGenerateResult: ...

    @overload
    async def generate(self, kind: Literal["zonos2/audio.speech"], *, inputs: Zonos2AudioSpeechInputs, params: Zonos2AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Zonos2AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Zonos2AudioSpeechResult: ...

    @overload
    async def generate(self, kind: Literal["zonos3/audio.speech"], *, inputs: Zonos3AudioSpeechInputs, params: Zonos3AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Zonos3AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Zonos3AudioSpeechResult: ...

    async def generate(self, kind: str, *, inputs: Mapping[str, Any], params: Mapping[str, Any] | None = None, formats: Mapping[str, Any] | None = None, components: Mapping[str, Any] | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Any:
        """Runs a job and waits for it. Takes the arguments of `GGen.generate`; `on_progress` and
        `on_log` run on the event loop. Cancelling the task cancels the job."""
        return await self._generate(kind, inputs=inputs, params=params, formats=formats, components=components, id=id, on_progress=on_progress, on_log=on_log)

    async def _generate(self, kind: str, *, inputs: Mapping[str, Any], params: Mapping[str, Any] | None = None, formats: Mapping[str, Any] | None = None, components: Mapping[str, Any] | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Any:
        raise NotImplementedError
