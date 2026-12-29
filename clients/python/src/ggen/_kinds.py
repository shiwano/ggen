# Generated from openapi.json by scripts/generate.py. Do not edit.
from __future__ import annotations

import os
from collections.abc import Mapping
from typing import TYPE_CHECKING, Any, Literal, NotRequired, TypedDict, cast, overload

from ._outputs import (
    Audio,
    Beats,
    Box,
    Cameras,
    Caption,
    Classes,
    Detections,
    Embedding,
    Faces,
    Image,
    Images,
    Intrinsics,
    Poses,
    Raster,
    Result,
    Shots,
    Tracks,
    Trajectories,
    Transcript,
    Video,
)

if TYPE_CHECKING:
    from ._client import Job, LogCallback, ProgressCallback

ErrorCode = Literal["INPUT_INVALID", "UNSUPPORTED", "MODEL_UNAVAILABLE", "NOT_FOUND", "JOB_CONFLICT", "UNAUTHORIZED", "PAYLOAD_TOO_LARGE", "REQUEST_TIMEOUT", "OUT_OF_MEMORY", "CANCELLED", "VERSION_MISMATCH", "PROVIDER_FAILED", "SERVER_STOPPING", "INTERNAL"]
"""The server's error codes."""

Kind = Literal["ace_step/audio.generate", "anima/image.generate", "anyline/image.lineart", "beat_this/audio.beats", "ben2/image.matte", "birefnet/image.matte", "birefnet:matting/image.matte", "bs_roformer/audio.separate", "cohere_asr2/audio.transcribe", "cotracker3/video.track_points", "ddcolor/image.colorize", "depth_anything3/image.geometry", "depth_anything3:video/video.reconstruct", "dinov2/image.embed", "dwpose/image.pose", "fgt/video.inpaint", "fibo2/image.edit", "fibo2/image.generate", "fish_drama3/audio.speech", "flux3/image.edit", "flux3/image.generate", "git/image.caption", "git:vatex/video.caption", "htdemucs/audio.separate", "ideogram4/image.generate", "irodori_tts/audio.speech", "kandinsky_imagesr/image.upscale", "krea2/image.generate", "lama/image.inpaint", "ltx2/video.generate", "ltx2:base/video.generate", "minimax_h3/video.generate", "minimax_h3:base/video.generate", "minimax_h3:ref2va/video.generate", "minimax_h3:ref2va_base/video.generate", "minimax_h3_image/image.edit", "minimax_music3/audio.generate", "moge2/image.geometry", "moge3/image.geometry", "moss_image/image.generate", "moss_soundeffect/audio.generate", "moss_transcribe_diarize/audio.transcribe", "nafnet/image.enhance", "nafnet:deblur/image.enhance", "qwen3_asr/audio.transcribe", "qwen3_tts/audio.speech", "qwen3_tts:voicedesign/audio.speech", "qwen_image2_1/image.edit", "qwen_image2_1/image.generate", "real_cugan/image.upscale", "realesrgan/image.upscale", "realesrgan:animevideov3/image.upscale", "relay_vsr/video.upscale", "rf_detr/image.detect", "rf_detr/video.track", "rife/video.interpolate", "rtmw/image.pose", "sam/image.segment", "sam2_1/image.segment", "sam2_1/video.segment", "sam3/image.segment", "sam3_1/image.segment", "sam3_1/video.segment", "seedvr2/video.upscale", "sidon/audio.enhance", "siglip2/image.embed", "siglip2/text.embed", "stable_audio/audio.generate", "transnet2/video.shots", "video_depth_anything/video.geometry", "video_depth_anything:metric/video.geometry", "videomae/video.classify", "videoprism/text.embed", "videoprism/video.embed", "vitmatte/image.matte", "voice_isolator/audio.enhance", "voxcpm2/audio.speech", "yue2/audio.generate", "yunet/image.detect_face", "z_image/image.generate", "zonos2/audio.speech", "zonos3/audio.speech"]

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


class Take(TypedDict):
    text: str
    audio: Media


class VoiceReference(TypedDict):
    audio: Media
    text: NotRequired[str]


class Point(TypedDict):
    """A pixel; `foreground`, true by default, is whether it belongs to the subject."""

    x: int
    y: int
    foreground: NotRequired[bool]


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


class BeatsFormats(TypedDict, total=False):
    beats: Literal["json"]


class DetectionsFormats(TypedDict, total=False):
    detections: Literal["json"]


class EmbeddingFormats(TypedDict, total=False):
    embedding: Literal["json"]


class ImageFormats(TypedDict, total=False):
    image: Literal["png"]


class RasterFormats(TypedDict, total=False):
    raster: Literal["f32"]


class ShotsFormats(TypedDict, total=False):
    shots: Literal["json"]


class TracksFormats(TypedDict, total=False):
    tracks: Literal["json"]


class PosesFormats(TypedDict, total=False):
    poses: Literal["json"]


class FacesFormats(TypedDict, total=False):
    faces: Literal["json"]


class CaptionFormats(TypedDict, total=False):
    caption: Literal["json"]


class ClassesFormats(TypedDict, total=False):
    classes: Literal["json"]


class TrajectoriesFormats(TypedDict, total=False):
    trajectories: Literal["json"]


class TranscriptFormats(TypedDict, total=False):
    transcript: Literal["json"]


class VideoFormats(TypedDict, total=False):
    """The video, with its audio."""

    video: Literal["webm"]


class VideoAndFramesFormats(TypedDict):
    """The video, with its audio, and its 0-based `frames` as PNG; a negative one counts from the end."""

    video: NotRequired[Literal["webm"]]
    frames: list[int]


class VideoFramesFormats(TypedDict):
    """Every frame of the video."""

    images: Literal["png"]


class VideoFrameFormats(TypedDict):
    """The 0-based `frame` of the video; a negative one counts from the end."""

    image: Literal["png"]
    frame: int


class VideoAudioFormats(TypedDict):
    """The audio of the video alone."""

    audio: Literal["wav", "ogg"]


class VideoRasterFormats(TypedDict):
    """The float32 values of every frame of the video."""

    raster: Literal["f32"]


MEDIA_INPUTS: dict[str, tuple[str, ...]] = {
    "ace_step/audio.generate": (),
    "anima/image.generate": (),
    "anyline/image.lineart": ("images",),
    "beat_this/audio.beats": ("audios",),
    "ben2/image.matte": ("images",),
    "birefnet/image.matte": ("images",),
    "birefnet:matting/image.matte": ("images",),
    "bs_roformer/audio.separate": ("audios",),
    "cohere_asr2/audio.transcribe": ("audios",),
    "cotracker3/video.track_points": ("videos",),
    "ddcolor/image.colorize": ("images",),
    "depth_anything3/image.geometry": ("images",),
    "depth_anything3:video/video.reconstruct": ("videos",),
    "dinov2/image.embed": ("images",),
    "dwpose/image.pose": ("images",),
    "fgt/video.inpaint": ("masks", "videos",),
    "fibo2/image.edit": ("images",),
    "fibo2/image.generate": (),
    "fish_drama3/audio.speech": ("previousTakes", "references",),
    "flux3/image.edit": ("images",),
    "flux3/image.generate": (),
    "git/image.caption": ("images",),
    "git:vatex/video.caption": ("videos",),
    "htdemucs/audio.separate": ("audios",),
    "ideogram4/image.generate": (),
    "irodori_tts/audio.speech": ("references",),
    "kandinsky_imagesr/image.upscale": ("images",),
    "krea2/image.generate": (),
    "lama/image.inpaint": ("images", "masks",),
    "ltx2/video.generate": ("images",),
    "ltx2:base/video.generate": ("images",),
    "minimax_h3/video.generate": ("images",),
    "minimax_h3:base/video.generate": ("images",),
    "minimax_h3:ref2va/video.generate": ("audios", "guideAudios", "guideImages", "images", "videos",),
    "minimax_h3:ref2va_base/video.generate": ("audios", "guideAudios", "guideImages", "images", "videos",),
    "minimax_h3_image/image.edit": ("images",),
    "minimax_music3/audio.generate": (),
    "moge2/image.geometry": ("images",),
    "moge3/image.geometry": ("images",),
    "moss_image/image.generate": (),
    "moss_soundeffect/audio.generate": (),
    "moss_transcribe_diarize/audio.transcribe": ("audios",),
    "nafnet/image.enhance": ("images",),
    "nafnet:deblur/image.enhance": ("images",),
    "qwen3_asr/audio.transcribe": ("audios",),
    "qwen3_tts/audio.speech": ("references",),
    "qwen3_tts:voicedesign/audio.speech": (),
    "qwen_image2_1/image.edit": ("images",),
    "qwen_image2_1/image.generate": (),
    "real_cugan/image.upscale": ("images",),
    "realesrgan/image.upscale": ("images",),
    "realesrgan:animevideov3/image.upscale": ("images",),
    "relay_vsr/video.upscale": ("videos",),
    "rf_detr/image.detect": ("images",),
    "rf_detr/video.track": ("videos",),
    "rife/video.interpolate": ("videos",),
    "rtmw/image.pose": ("images",),
    "sam/image.segment": ("images",),
    "sam2_1/image.segment": ("images",),
    "sam2_1/video.segment": ("videos",),
    "sam3/image.segment": ("images",),
    "sam3_1/image.segment": ("images",),
    "sam3_1/video.segment": ("videos",),
    "seedvr2/video.upscale": ("videos",),
    "sidon/audio.enhance": ("audios",),
    "siglip2/image.embed": ("images",),
    "siglip2/text.embed": (),
    "stable_audio/audio.generate": (),
    "transnet2/video.shots": ("videos",),
    "video_depth_anything/video.geometry": ("videos",),
    "video_depth_anything:metric/video.geometry": ("videos",),
    "videomae/video.classify": ("videos",),
    "videoprism/text.embed": (),
    "videoprism/video.embed": ("videos",),
    "vitmatte/image.matte": ("images", "masks",),
    "voice_isolator/audio.enhance": ("audios",),
    "voxcpm2/audio.speech": ("references",),
    "yue2/audio.generate": (),
    "yunet/image.detect_face": ("images",),
    "z_image/image.generate": (),
    "zonos2/audio.speech": ("references",),
    "zonos3/audio.speech": ("references",),
}
"""The input keys of each kind that hold files."""


class AceStepAudioGenerateInputs(TypedDict):
    """The inputs of "ace_step/audio.generate"."""

    lyrics: NotRequired[str]
    negativePrompt: NotRequired[str]
    prompt: str


class AceStepAudioGenerateParams(TypedDict, total=False):
    """The params of "ace_step/audio.generate"; an absent key takes the default."""

    bpm: int
    cfgScale: float
    duration: int
    keyscale: str
    language: str
    lmCfgScale: float
    lmRepetitionPenalty: float
    lmTemperature: float
    lmTopK: int
    lmTopP: float
    sampler: Literal["euler", "heun"]
    seed: int
    shift: float
    steps: int
    thinking: bool
    timesignature: str


class AceStepAudioGenerateComponents(TypedDict, total=False):
    """The components of "ace_step/audio.generate"; an absent key takes the default."""

    model: Component


class AceStepAudioGenerateModel(TypedDict):
    """The kind "ace_step/audio.generate", with the components that replace its defaults."""

    kind: Literal["ace_step/audio.generate"]
    components: NotRequired[AceStepAudioGenerateComponents]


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
    eta: float
    sampler: Literal["euler", "euler_a", "heun", "dpm2", "dpm++2s_a", "dpm++2m", "dpm++2mv2", "ipndm", "ipndm_v", "lcm", "ddim_trailing", "tcd", "res_multistep", "res_2s", "er_sde", "euler_cfg_pp", "euler_ge", "lms"]
    scheduler: Literal["discrete", "karras", "exponential", "sgm_uniform", "simple", "smoothstep", "kl_optimal", "lcm", "bong_tangent", "ltx2", "logit_normal", "flux2", "flux", "beta", "llada_image"]
    seed: int
    shift: float
    steps: int


class AnimaImageGenerateComponents(TypedDict, total=False):
    """The components of "anima/image.generate"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class AnimaImageGenerateModel(TypedDict):
    """The kind "anima/image.generate", with the components that replace its defaults."""

    kind: Literal["anima/image.generate"]
    components: NotRequired[AnimaImageGenerateComponents]


class AnimaImageGenerateResult(Result):
    """The result of "anima/image.generate"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class AnylineImageLineartInputs(TypedDict):
    """The inputs of "anyline/image.lineart"."""

    images: list[Media]


class AnylineImageLineartParams(TypedDict, total=False):
    """The params of "anyline/image.lineart"; an absent key takes the default."""

    inputSize: int
    lowerBound: int
    minSize: int
    upperBound: int


class AnylineImageLineartComponents(TypedDict, total=False):
    """The components of "anyline/image.lineart"; an absent key takes the default."""

    model: Component


class AnylineImageLineartModel(TypedDict):
    """The kind "anyline/image.lineart", with the components that replace its defaults."""

    kind: Literal["anyline/image.lineart"]
    components: NotRequired[AnylineImageLineartComponents]


class AnylineImageLineartResult(Result):
    """The result of "anyline/image.lineart"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class BeatThisAudioBeatsInputs(TypedDict):
    """The inputs of "beat_this/audio.beats"."""

    audios: list[Media]


class BeatThisAudioBeatsParams(TypedDict, total=False):
    """The params of "beat_this/audio.beats"; an absent key takes the default."""



class BeatThisAudioBeatsComponents(TypedDict, total=False):
    """The components of "beat_this/audio.beats"; an absent key takes the default."""

    model: Component


class BeatThisAudioBeatsModel(TypedDict):
    """The kind "beat_this/audio.beats", with the components that replace its defaults."""

    kind: Literal["beat_this/audio.beats"]
    components: NotRequired[BeatThisAudioBeatsComponents]


class BeatThisAudioBeatsResult(Result):
    """The result of "beat_this/audio.beats"."""

    @property
    def beats(self) -> Beats:
        return cast(Beats, self["beats"])


class Ben2ImageMatteInputs(TypedDict):
    """The inputs of "ben2/image.matte"."""

    images: list[Media]


class Ben2ImageMatteParams(TypedDict, total=False):
    """The params of "ben2/image.matte"; an absent key takes the default."""

    inputSize: int
    refineForeground: bool


class Ben2ImageMatteComponents(TypedDict, total=False):
    """The components of "ben2/image.matte"; an absent key takes the default."""

    model: Component


class Ben2ImageMatteModel(TypedDict):
    """The kind "ben2/image.matte", with the components that replace its defaults."""

    kind: Literal["ben2/image.matte"]
    components: NotRequired[Ben2ImageMatteComponents]


class Ben2ImageMatteResult(Result):
    """The result of "ben2/image.matte"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])

    @property
    def mask(self) -> Image:
        return cast(Image, self["mask"])


class BirefnetImageMatteInputs(TypedDict):
    """The inputs of "birefnet/image.matte"."""

    images: list[Media]


class BirefnetImageMatteParams(TypedDict, total=False):
    """The params of "birefnet/image.matte"; an absent key takes the default."""

    inputSize: int


class BirefnetImageMatteComponents(TypedDict, total=False):
    """The components of "birefnet/image.matte"; an absent key takes the default."""

    model: Component


class BirefnetImageMatteModel(TypedDict):
    """The kind "birefnet/image.matte", with the components that replace its defaults."""

    kind: Literal["birefnet/image.matte"]
    components: NotRequired[BirefnetImageMatteComponents]


class BirefnetImageMatteResult(Result):
    """The result of "birefnet/image.matte"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])

    @property
    def mask(self) -> Image:
        return cast(Image, self["mask"])


class BirefnetMattingImageMatteInputs(TypedDict):
    """The inputs of "birefnet:matting/image.matte"."""

    images: list[Media]


class BirefnetMattingImageMatteParams(TypedDict, total=False):
    """The params of "birefnet:matting/image.matte"; an absent key takes the default."""

    inputSize: int


class BirefnetMattingImageMatteComponents(TypedDict, total=False):
    """The components of "birefnet:matting/image.matte"; an absent key takes the default."""

    model: Component


class BirefnetMattingImageMatteModel(TypedDict):
    """The kind "birefnet:matting/image.matte", with the components that replace its defaults."""

    kind: Literal["birefnet:matting/image.matte"]
    components: NotRequired[BirefnetMattingImageMatteComponents]


class BirefnetMattingImageMatteResult(Result):
    """The result of "birefnet:matting/image.matte"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])

    @property
    def mask(self) -> Image:
        return cast(Image, self["mask"])


class BsRoformerAudioSeparateInputs(TypedDict):
    """The inputs of "bs_roformer/audio.separate"."""

    audios: list[Media]


class BsRoformerAudioSeparateParams(TypedDict, total=False):
    """The params of "bs_roformer/audio.separate"; an absent key takes the default."""



class BsRoformerAudioSeparateComponents(TypedDict, total=False):
    """The components of "bs_roformer/audio.separate"; an absent key takes the default."""

    model: Component


class BsRoformerAudioSeparateModel(TypedDict):
    """The kind "bs_roformer/audio.separate", with the components that replace its defaults."""

    kind: Literal["bs_roformer/audio.separate"]
    components: NotRequired[BsRoformerAudioSeparateComponents]


class BsRoformerAudioSeparateResult(Result):
    """The result of "bs_roformer/audio.separate"."""

    @property
    def instrumental(self) -> Audio:
        return cast(Audio, self["instrumental"])

    @property
    def vocals(self) -> Audio:
        return cast(Audio, self["vocals"])


class CohereAsr2AudioTranscribeInputs(TypedDict):
    """The inputs of "cohere_asr2/audio.transcribe"."""

    audios: list[Media]


class CohereAsr2AudioTranscribeParams(TypedDict, total=False):
    """The params of "cohere_asr2/audio.transcribe"; an absent key takes the default."""

    language: Literal["ar", "de", "el", "en", "es", "fr", "it", "ja", "ko", "nl", "pl", "pt", "vi", "zh"]
    maxTokens: int
    numBeams: int
    timestamps: bool
    transcriptMode: Literal["verbatim", "clean"]


class CohereAsr2AudioTranscribeComponents(TypedDict, total=False):
    """The components of "cohere_asr2/audio.transcribe"; an absent key takes the default."""

    model: Component


class CohereAsr2AudioTranscribeModel(TypedDict):
    """The kind "cohere_asr2/audio.transcribe", with the components that replace its defaults."""

    kind: Literal["cohere_asr2/audio.transcribe"]
    components: NotRequired[CohereAsr2AudioTranscribeComponents]


class CohereAsr2AudioTranscribeResult(Result):
    """The result of "cohere_asr2/audio.transcribe"."""

    @property
    def transcript(self) -> Transcript:
        return cast(Transcript, self["transcript"])


class Cotracker3VideoTrackPointsInputs(TypedDict):
    """The inputs of "cotracker3/video.track_points"."""

    points: list[Point]
    videos: list[VideoInput]


class Cotracker3VideoTrackPointsParams(TypedDict, total=False):
    """The params of "cotracker3/video.track_points"; an absent key takes the default."""



class Cotracker3VideoTrackPointsComponents(TypedDict, total=False):
    """The components of "cotracker3/video.track_points"; an absent key takes the default."""

    model: Component


class Cotracker3VideoTrackPointsModel(TypedDict):
    """The kind "cotracker3/video.track_points", with the components that replace its defaults."""

    kind: Literal["cotracker3/video.track_points"]
    components: NotRequired[Cotracker3VideoTrackPointsComponents]


class Cotracker3VideoTrackPointsResult(Result):
    """The result of "cotracker3/video.track_points"."""

    @property
    def trajectories(self) -> Trajectories:
        return cast(Trajectories, self["trajectories"])


class DdcolorImageColorizeInputs(TypedDict):
    """The inputs of "ddcolor/image.colorize"."""

    images: list[Media]


class DdcolorImageColorizeParams(TypedDict, total=False):
    """The params of "ddcolor/image.colorize"; an absent key takes the default."""



class DdcolorImageColorizeComponents(TypedDict, total=False):
    """The components of "ddcolor/image.colorize"; an absent key takes the default."""

    model: Component


class DdcolorImageColorizeModel(TypedDict):
    """The kind "ddcolor/image.colorize", with the components that replace its defaults."""

    kind: Literal["ddcolor/image.colorize"]
    components: NotRequired[DdcolorImageColorizeComponents]


class DdcolorImageColorizeResult(Result):
    """The result of "ddcolor/image.colorize"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class DepthAnything3ImageGeometryInputs(TypedDict):
    """The inputs of "depth_anything3/image.geometry"."""

    images: list[Media]


class DepthAnything3ImageGeometryParams(TypedDict, total=False):
    """The params of "depth_anything3/image.geometry"; an absent key takes the default."""

    inputSize: int


class DepthAnything3ImageGeometryComponents(TypedDict, total=False):
    """The components of "depth_anything3/image.geometry"; an absent key takes the default."""

    model: Component


class DepthAnything3ImageGeometryModel(TypedDict):
    """The kind "depth_anything3/image.geometry", with the components that replace its defaults."""

    kind: Literal["depth_anything3/image.geometry"]
    components: NotRequired[DepthAnything3ImageGeometryComponents]


class DepthAnything3ImageGeometryResult(Result):
    """The result of "depth_anything3/image.geometry"."""

    @property
    def confidence(self) -> Raster:
        return cast(Raster, self["confidence"])

    @property
    def depth(self) -> Raster:
        return cast(Raster, self["depth"])

    @property
    def intrinsics(self) -> Intrinsics:
        return cast(Intrinsics, self["intrinsics"])

    @property
    def points(self) -> Raster:
        return cast(Raster, self["points"])


class DepthAnything3VideoVideoReconstructInputs(TypedDict):
    """The inputs of "depth_anything3:video/video.reconstruct"."""

    videos: list[VideoInput]


class DepthAnything3VideoVideoReconstructParams(TypedDict, total=False):
    """The params of "depth_anything3:video/video.reconstruct"; an absent key takes the default."""

    inputSize: int
    window: int


class DepthAnything3VideoVideoReconstructComponents(TypedDict, total=False):
    """The components of "depth_anything3:video/video.reconstruct"; an absent key takes the default."""

    model: Component


class DepthAnything3VideoVideoReconstructModel(TypedDict):
    """The kind "depth_anything3:video/video.reconstruct", with the components that replace its defaults."""

    kind: Literal["depth_anything3:video/video.reconstruct"]
    components: NotRequired[DepthAnything3VideoVideoReconstructComponents]


class DepthAnything3VideoVideoReconstructResult(Result):
    """The result of "depth_anything3:video/video.reconstruct"."""

    @property
    def cameras(self) -> Cameras:
        return cast(Cameras, self["cameras"])

    @property
    def depth(self) -> Raster:
        return cast(Raster, self["depth"])

    @property
    def points(self) -> Raster:
        return cast(Raster, self["points"])


class Dinov2ImageEmbedInputs(TypedDict):
    """The inputs of "dinov2/image.embed"."""

    images: list[Media]


class Dinov2ImageEmbedParams(TypedDict, total=False):
    """The params of "dinov2/image.embed"; an absent key takes the default."""



class Dinov2ImageEmbedComponents(TypedDict, total=False):
    """The components of "dinov2/image.embed"; an absent key takes the default."""

    model: Component


class Dinov2ImageEmbedModel(TypedDict):
    """The kind "dinov2/image.embed", with the components that replace its defaults."""

    kind: Literal["dinov2/image.embed"]
    components: NotRequired[Dinov2ImageEmbedComponents]


class Dinov2ImageEmbedResult(Result):
    """The result of "dinov2/image.embed"."""

    @property
    def embedding(self) -> Embedding:
        return cast(Embedding, self["embedding"])


class DwposeImagePoseInputs(TypedDict):
    """The inputs of "dwpose/image.pose"."""

    images: list[Media]


class DwposeImagePoseParams(TypedDict, total=False):
    """The params of "dwpose/image.pose"; an absent key takes the default."""

    boxes: list[Box]
    drawBody: bool
    drawFace: bool
    drawHands: bool
    scoreThreshold: float


class DwposeImagePoseComponents(TypedDict, total=False):
    """The components of "dwpose/image.pose"; an absent key takes the default."""

    model: Component


class DwposeImagePoseModel(TypedDict):
    """The kind "dwpose/image.pose", with the components that replace its defaults."""

    kind: Literal["dwpose/image.pose"]
    components: NotRequired[DwposeImagePoseComponents]


class DwposeImagePoseResult(Result):
    """The result of "dwpose/image.pose"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])

    @property
    def poses(self) -> Poses:
        return cast(Poses, self["poses"])


class FgtVideoInpaintInputs(TypedDict):
    """The inputs of "fgt/video.inpaint"."""

    masks: list[VideoInput]
    videos: list[VideoInput]


class FgtVideoInpaintParams(TypedDict, total=False):
    """The params of "fgt/video.inpaint"; an absent key takes the default."""

    maskGrow: int
    trackIds: list[int]


class FgtVideoInpaintComponents(TypedDict, total=False):
    """The components of "fgt/video.inpaint"; an absent key takes the default."""

    flowModel: Component
    model: Component


class FgtVideoInpaintModel(TypedDict):
    """The kind "fgt/video.inpaint", with the components that replace its defaults."""

    kind: Literal["fgt/video.inpaint"]
    components: NotRequired[FgtVideoInpaintComponents]


class FgtVideoInpaintResult(Result):
    """The result of "fgt/video.inpaint", with `formats.video` or no `formats`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class FgtVideoInpaintVideoFramesResult(FgtVideoInpaintResult):
    """The result of "fgt/video.inpaint", with `formats.frames`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class FgtVideoInpaintFramesResult(Result):
    """The result of "fgt/video.inpaint", with `formats.images`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class FgtVideoInpaintFrameResult(Result):
    """The result of "fgt/video.inpaint", with `formats.image`."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class FgtVideoInpaintAudioResult(Result):
    """The result of "fgt/video.inpaint", with `formats.audio`."""

    @property
    def audio(self) -> Audio | None:
        return cast(Audio | None, self.get("audio"))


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
    eta: float
    sampler: Literal["euler", "euler_a", "heun", "dpm2", "dpm++2s_a", "dpm++2m", "dpm++2mv2", "ipndm", "ipndm_v", "lcm", "ddim_trailing", "tcd", "res_multistep", "res_2s", "er_sde", "euler_cfg_pp", "euler_ge", "lms"]
    scheduler: Literal["discrete", "karras", "exponential", "sgm_uniform", "simple", "smoothstep", "kl_optimal", "lcm", "bong_tangent", "ltx2", "logit_normal", "flux2", "flux", "beta", "llada_image"]
    seed: int
    shift: float
    steps: int


class Fibo2ImageEditComponents(TypedDict, total=False):
    """The components of "fibo2/image.edit"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class Fibo2ImageEditModel(TypedDict):
    """The kind "fibo2/image.edit", with the components that replace its defaults."""

    kind: Literal["fibo2/image.edit"]
    components: NotRequired[Fibo2ImageEditComponents]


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
    eta: float
    sampler: Literal["euler", "euler_a", "heun", "dpm2", "dpm++2s_a", "dpm++2m", "dpm++2mv2", "ipndm", "ipndm_v", "lcm", "ddim_trailing", "tcd", "res_multistep", "res_2s", "er_sde", "euler_cfg_pp", "euler_ge", "lms"]
    scheduler: Literal["discrete", "karras", "exponential", "sgm_uniform", "simple", "smoothstep", "kl_optimal", "lcm", "bong_tangent", "ltx2", "logit_normal", "flux2", "flux", "beta", "llada_image"]
    seed: int
    shift: float
    steps: int


class Fibo2ImageGenerateComponents(TypedDict, total=False):
    """The components of "fibo2/image.generate"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class Fibo2ImageGenerateModel(TypedDict):
    """The kind "fibo2/image.generate", with the components that replace its defaults."""

    kind: Literal["fibo2/image.generate"]
    components: NotRequired[Fibo2ImageGenerateComponents]


class Fibo2ImageGenerateResult(Result):
    """The result of "fibo2/image.generate"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class FishDrama3AudioSpeechInputs(TypedDict):
    """The inputs of "fish_drama3/audio.speech"."""

    previousTakes: NotRequired[list[Take]]
    prompt: str
    references: NotRequired[list[VoiceReference]]


class FishDrama3AudioSpeechParams(TypedDict, total=False):
    """The params of "fish_drama3/audio.speech"; an absent key takes the default."""

    maxFrames: int
    seed: int
    shortenLongPauses: bool
    temperature: float
    topK: int
    topP: float


class FishDrama3AudioSpeechComponents(TypedDict, total=False):
    """The components of "fish_drama3/audio.speech"; an absent key takes the default."""

    asr: Component
    model: Component


class FishDrama3AudioSpeechModel(TypedDict):
    """The kind "fish_drama3/audio.speech", with the components that replace its defaults."""

    kind: Literal["fish_drama3/audio.speech"]
    components: NotRequired[FishDrama3AudioSpeechComponents]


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
    eta: float
    sampler: Literal["euler", "euler_a", "heun", "dpm2", "dpm++2s_a", "dpm++2m", "dpm++2mv2", "ipndm", "ipndm_v", "lcm", "ddim_trailing", "tcd", "res_multistep", "res_2s", "er_sde", "euler_cfg_pp", "euler_ge", "lms"]
    scheduler: Literal["discrete", "karras", "exponential", "sgm_uniform", "simple", "smoothstep", "kl_optimal", "lcm", "bong_tangent", "ltx2", "logit_normal", "flux2", "flux", "beta", "llada_image"]
    seed: int
    shift: float
    steps: int


class Flux3ImageEditComponents(TypedDict, total=False):
    """The components of "flux3/image.edit"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class Flux3ImageEditModel(TypedDict):
    """The kind "flux3/image.edit", with the components that replace its defaults."""

    kind: Literal["flux3/image.edit"]
    components: NotRequired[Flux3ImageEditComponents]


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
    eta: float
    sampler: Literal["euler", "euler_a", "heun", "dpm2", "dpm++2s_a", "dpm++2m", "dpm++2mv2", "ipndm", "ipndm_v", "lcm", "ddim_trailing", "tcd", "res_multistep", "res_2s", "er_sde", "euler_cfg_pp", "euler_ge", "lms"]
    scheduler: Literal["discrete", "karras", "exponential", "sgm_uniform", "simple", "smoothstep", "kl_optimal", "lcm", "bong_tangent", "ltx2", "logit_normal", "flux2", "flux", "beta", "llada_image"]
    seed: int
    shift: float
    steps: int


class Flux3ImageGenerateComponents(TypedDict, total=False):
    """The components of "flux3/image.generate"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class Flux3ImageGenerateModel(TypedDict):
    """The kind "flux3/image.generate", with the components that replace its defaults."""

    kind: Literal["flux3/image.generate"]
    components: NotRequired[Flux3ImageGenerateComponents]


class Flux3ImageGenerateResult(Result):
    """The result of "flux3/image.generate"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class GitImageCaptionInputs(TypedDict):
    """The inputs of "git/image.caption"."""

    images: list[Media]


class GitImageCaptionParams(TypedDict, total=False):
    """The params of "git/image.caption"; an absent key takes the default."""



class GitImageCaptionComponents(TypedDict, total=False):
    """The components of "git/image.caption"; an absent key takes the default."""

    model: Component


class GitImageCaptionModel(TypedDict):
    """The kind "git/image.caption", with the components that replace its defaults."""

    kind: Literal["git/image.caption"]
    components: NotRequired[GitImageCaptionComponents]


class GitImageCaptionResult(Result):
    """The result of "git/image.caption"."""

    @property
    def caption(self) -> Caption:
        return cast(Caption, self["caption"])


class GitVatexVideoCaptionInputs(TypedDict):
    """The inputs of "git:vatex/video.caption"."""

    videos: list[VideoInput]


class GitVatexVideoCaptionParams(TypedDict, total=False):
    """The params of "git:vatex/video.caption"; an absent key takes the default."""



class GitVatexVideoCaptionComponents(TypedDict, total=False):
    """The components of "git:vatex/video.caption"; an absent key takes the default."""

    model: Component


class GitVatexVideoCaptionModel(TypedDict):
    """The kind "git:vatex/video.caption", with the components that replace its defaults."""

    kind: Literal["git:vatex/video.caption"]
    components: NotRequired[GitVatexVideoCaptionComponents]


class GitVatexVideoCaptionResult(Result):
    """The result of "git:vatex/video.caption"."""

    @property
    def caption(self) -> Caption:
        return cast(Caption, self["caption"])


class HtdemucsAudioSeparateInputs(TypedDict):
    """The inputs of "htdemucs/audio.separate"."""

    audios: list[Media]


class HtdemucsAudioSeparateParams(TypedDict, total=False):
    """The params of "htdemucs/audio.separate"; an absent key takes the default."""



class HtdemucsAudioSeparateComponents(TypedDict, total=False):
    """The components of "htdemucs/audio.separate"; an absent key takes the default."""

    model: Component


class HtdemucsAudioSeparateModel(TypedDict):
    """The kind "htdemucs/audio.separate", with the components that replace its defaults."""

    kind: Literal["htdemucs/audio.separate"]
    components: NotRequired[HtdemucsAudioSeparateComponents]


class HtdemucsAudioSeparateResult(Result):
    """The result of "htdemucs/audio.separate"."""

    @property
    def bass(self) -> Audio:
        return cast(Audio, self["bass"])

    @property
    def drums(self) -> Audio:
        return cast(Audio, self["drums"])

    @property
    def other(self) -> Audio:
        return cast(Audio, self["other"])

    @property
    def vocals(self) -> Audio:
        return cast(Audio, self["vocals"])


class Ideogram4ImageGenerateInputs(TypedDict):
    """The inputs of "ideogram4/image.generate"."""

    height: int
    prompt: str
    width: int


class Ideogram4ImageGenerateParams(TypedDict, total=False):
    """The params of "ideogram4/image.generate"; an absent key takes the default."""

    cfgScale: float
    eta: float
    sampler: Literal["euler", "euler_a", "heun", "dpm2", "dpm++2s_a", "dpm++2m", "dpm++2mv2", "ipndm", "ipndm_v", "lcm", "ddim_trailing", "tcd", "res_multistep", "res_2s", "er_sde", "euler_cfg_pp", "euler_ge", "lms"]
    scheduler: Literal["discrete", "karras", "exponential", "sgm_uniform", "simple", "smoothstep", "kl_optimal", "lcm", "bong_tangent", "ltx2", "logit_normal", "flux2", "flux", "beta", "llada_image"]
    seed: int
    shift: float
    steps: int


class Ideogram4ImageGenerateComponents(TypedDict, total=False):
    """The components of "ideogram4/image.generate"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    uncondDiffusionModel: Component
    vae: Component


class Ideogram4ImageGenerateModel(TypedDict):
    """The kind "ideogram4/image.generate", with the components that replace its defaults."""

    kind: Literal["ideogram4/image.generate"]
    components: NotRequired[Ideogram4ImageGenerateComponents]


class Ideogram4ImageGenerateResult(Result):
    """The result of "ideogram4/image.generate"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class IrodoriTtsAudioSpeechInputs(TypedDict):
    """The inputs of "irodori_tts/audio.speech"."""

    instruct: NotRequired[str]
    prompt: str
    references: NotRequired[list[VoiceReference]]


class IrodoriTtsAudioSpeechParams(TypedDict, total=False):
    """The params of "irodori_tts/audio.speech"; an absent key takes the default."""

    captionCfgScale: float
    cfgMaxT: float
    cfgMinT: float
    cfgMode: Literal["independent", "joint", "alternating"]
    duration: float
    durationScale: float
    scheduler: Literal["linear", "sway"]
    seed: int
    speakerCfgScale: float
    steps: int
    swayCoefficient: float
    textCfgScale: float


class IrodoriTtsAudioSpeechComponents(TypedDict, total=False):
    """The components of "irodori_tts/audio.speech"; an absent key takes the default."""

    model: Component


class IrodoriTtsAudioSpeechModel(TypedDict):
    """The kind "irodori_tts/audio.speech", with the components that replace its defaults."""

    kind: Literal["irodori_tts/audio.speech"]
    components: NotRequired[IrodoriTtsAudioSpeechComponents]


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


class KandinskyImagesrImageUpscaleModel(TypedDict):
    """The kind "kandinsky_imagesr/image.upscale", with the components that replace its defaults."""

    kind: Literal["kandinsky_imagesr/image.upscale"]
    components: NotRequired[KandinskyImagesrImageUpscaleComponents]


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
    eta: float
    sampler: Literal["euler", "euler_a", "heun", "dpm2", "dpm++2s_a", "dpm++2m", "dpm++2mv2", "ipndm", "ipndm_v", "lcm", "ddim_trailing", "tcd", "res_multistep", "res_2s", "er_sde", "euler_cfg_pp", "euler_ge", "lms"]
    scheduler: Literal["discrete", "karras", "exponential", "sgm_uniform", "simple", "smoothstep", "kl_optimal", "lcm", "bong_tangent", "ltx2", "logit_normal", "flux2", "flux", "beta", "llada_image"]
    seed: int
    shift: float
    steps: int


class Krea2ImageGenerateComponents(TypedDict, total=False):
    """The components of "krea2/image.generate"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class Krea2ImageGenerateModel(TypedDict):
    """The kind "krea2/image.generate", with the components that replace its defaults."""

    kind: Literal["krea2/image.generate"]
    components: NotRequired[Krea2ImageGenerateComponents]


class Krea2ImageGenerateResult(Result):
    """The result of "krea2/image.generate"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class LamaImageInpaintInputs(TypedDict):
    """The inputs of "lama/image.inpaint"."""

    images: list[Media]
    masks: list[Media]


class LamaImageInpaintParams(TypedDict, total=False):
    """The params of "lama/image.inpaint"; an absent key takes the default."""

    cropPadding: int


class LamaImageInpaintComponents(TypedDict, total=False):
    """The components of "lama/image.inpaint"; an absent key takes the default."""

    model: Component


class LamaImageInpaintModel(TypedDict):
    """The kind "lama/image.inpaint", with the components that replace its defaults."""

    kind: Literal["lama/image.inpaint"]
    components: NotRequired[LamaImageInpaintComponents]


class LamaImageInpaintResult(Result):
    """The result of "lama/image.inpaint"."""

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
    duration: float
    eta: float
    fps: int
    imageStrength: float
    length: int
    sampler: Literal["euler", "euler_a", "heun", "dpm2", "dpm++2s_a", "dpm++2m", "dpm++2mv2", "ipndm", "ipndm_v", "lcm", "ddim_trailing", "tcd", "res_multistep", "res_2s", "er_sde", "euler_cfg_pp", "euler_ge", "lms"]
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


class Ltx2VideoGenerateModel(TypedDict):
    """The kind "ltx2/video.generate", with the components that replace its defaults."""

    kind: Literal["ltx2/video.generate"]
    components: NotRequired[Ltx2VideoGenerateComponents]


class Ltx2VideoGenerateResult(Result):
    """The result of "ltx2/video.generate", with `formats.video` or no `formats`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class Ltx2VideoGenerateVideoFramesResult(Ltx2VideoGenerateResult):
    """The result of "ltx2/video.generate", with `formats.frames`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class Ltx2VideoGenerateFramesResult(Result):
    """The result of "ltx2/video.generate", with `formats.images`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class Ltx2VideoGenerateFrameResult(Result):
    """The result of "ltx2/video.generate", with `formats.image`."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class Ltx2VideoGenerateAudioResult(Result):
    """The result of "ltx2/video.generate", with `formats.audio`."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class Ltx2BaseVideoGenerateInputs(TypedDict):
    """The inputs of "ltx2:base/video.generate"."""

    height: int
    images: NotRequired[list[Media]]
    negativePrompt: NotRequired[str]
    prompt: str
    width: int


class Ltx2BaseVideoGenerateParams(TypedDict, total=False):
    """The params of "ltx2:base/video.generate"; an absent key takes the default."""

    cfgScale: float
    duration: float
    eta: float
    fps: int
    imageStrength: float
    length: int
    sampler: Literal["euler", "euler_a", "heun", "dpm2", "dpm++2s_a", "dpm++2m", "dpm++2mv2", "ipndm", "ipndm_v", "lcm", "ddim_trailing", "tcd", "res_multistep", "res_2s", "er_sde", "euler_cfg_pp", "euler_ge", "lms"]
    scheduler: Literal["discrete", "karras", "exponential", "sgm_uniform", "simple", "smoothstep", "kl_optimal", "lcm", "bong_tangent", "ltx2", "logit_normal", "flux2", "flux", "beta", "llada_image"]
    seed: int
    shift: float
    steps: int


class Ltx2BaseVideoGenerateComponents(TypedDict, total=False):
    """The components of "ltx2:base/video.generate"; an absent key takes the default."""

    audioVae: Component
    diffusionModel: ComponentWithLoras
    embeddingsConnectors: Component
    llm: Component
    vae: Component


class Ltx2BaseVideoGenerateModel(TypedDict):
    """The kind "ltx2:base/video.generate", with the components that replace its defaults."""

    kind: Literal["ltx2:base/video.generate"]
    components: NotRequired[Ltx2BaseVideoGenerateComponents]


class Ltx2BaseVideoGenerateResult(Result):
    """The result of "ltx2:base/video.generate", with `formats.video` or no `formats`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class Ltx2BaseVideoGenerateVideoFramesResult(Ltx2BaseVideoGenerateResult):
    """The result of "ltx2:base/video.generate", with `formats.frames`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class Ltx2BaseVideoGenerateFramesResult(Result):
    """The result of "ltx2:base/video.generate", with `formats.images`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class Ltx2BaseVideoGenerateFrameResult(Result):
    """The result of "ltx2:base/video.generate", with `formats.image`."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class Ltx2BaseVideoGenerateAudioResult(Result):
    """The result of "ltx2:base/video.generate", with `formats.audio`."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class MinimaxH3VideoGenerateInputs(TypedDict):
    """The inputs of "minimax_h3/video.generate"."""

    height: int
    images: NotRequired[list[Media]]
    prompt: str
    width: int


class MinimaxH3VideoGenerateParams(TypedDict, total=False):
    """The params of "minimax_h3/video.generate"; an absent key takes the default."""

    cfgScale: float
    duration: float
    eta: float
    fps: int
    length: int
    sampler: Literal["euler", "euler_a", "heun", "dpm2", "dpm++2s_a", "dpm++2m", "dpm++2mv2", "ipndm", "ipndm_v", "lcm", "ddim_trailing", "tcd", "res_multistep", "res_2s", "er_sde", "euler_cfg_pp", "euler_ge", "lms"]
    scheduler: Literal["discrete", "karras", "exponential", "sgm_uniform", "simple", "smoothstep", "kl_optimal", "lcm", "bong_tangent", "ltx2", "logit_normal", "flux2", "flux", "beta", "llada_image"]
    seed: int
    shift: float
    steps: int


class MinimaxH3VideoGenerateComponents(TypedDict, total=False):
    """The components of "minimax_h3/video.generate"; an absent key takes the default."""

    audioVae: Component
    diffusionModel: ComponentWithLoras
    llm: ComponentWithLoras
    vae: Component


class MinimaxH3VideoGenerateModel(TypedDict):
    """The kind "minimax_h3/video.generate", with the components that replace its defaults."""

    kind: Literal["minimax_h3/video.generate"]
    components: NotRequired[MinimaxH3VideoGenerateComponents]


class MinimaxH3VideoGenerateResult(Result):
    """The result of "minimax_h3/video.generate", with `formats.video` or no `formats`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class MinimaxH3VideoGenerateVideoFramesResult(MinimaxH3VideoGenerateResult):
    """The result of "minimax_h3/video.generate", with `formats.frames`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class MinimaxH3VideoGenerateFramesResult(Result):
    """The result of "minimax_h3/video.generate", with `formats.images`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class MinimaxH3VideoGenerateFrameResult(Result):
    """The result of "minimax_h3/video.generate", with `formats.image`."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class MinimaxH3VideoGenerateAudioResult(Result):
    """The result of "minimax_h3/video.generate", with `formats.audio`."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class MinimaxH3BaseVideoGenerateInputs(TypedDict):
    """The inputs of "minimax_h3:base/video.generate"."""

    height: int
    images: NotRequired[list[Media]]
    prompt: str
    width: int


class MinimaxH3BaseVideoGenerateParams(TypedDict, total=False):
    """The params of "minimax_h3:base/video.generate"; an absent key takes the default."""

    cfgScale: float
    duration: float
    eta: float
    fps: int
    length: int
    sampler: Literal["euler", "euler_a", "heun", "dpm2", "dpm++2s_a", "dpm++2m", "dpm++2mv2", "ipndm", "ipndm_v", "lcm", "ddim_trailing", "tcd", "res_multistep", "res_2s", "er_sde", "euler_cfg_pp", "euler_ge", "lms"]
    scheduler: Literal["discrete", "karras", "exponential", "sgm_uniform", "simple", "smoothstep", "kl_optimal", "lcm", "bong_tangent", "ltx2", "logit_normal", "flux2", "flux", "beta", "llada_image"]
    seed: int
    shift: float
    steps: int


class MinimaxH3BaseVideoGenerateComponents(TypedDict, total=False):
    """The components of "minimax_h3:base/video.generate"; an absent key takes the default."""

    audioVae: Component
    diffusionModel: ComponentWithLoras
    llm: ComponentWithLoras
    vae: Component


class MinimaxH3BaseVideoGenerateModel(TypedDict):
    """The kind "minimax_h3:base/video.generate", with the components that replace its defaults."""

    kind: Literal["minimax_h3:base/video.generate"]
    components: NotRequired[MinimaxH3BaseVideoGenerateComponents]


class MinimaxH3BaseVideoGenerateResult(Result):
    """The result of "minimax_h3:base/video.generate", with `formats.video` or no `formats`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class MinimaxH3BaseVideoGenerateVideoFramesResult(MinimaxH3BaseVideoGenerateResult):
    """The result of "minimax_h3:base/video.generate", with `formats.frames`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class MinimaxH3BaseVideoGenerateFramesResult(Result):
    """The result of "minimax_h3:base/video.generate", with `formats.images`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class MinimaxH3BaseVideoGenerateFrameResult(Result):
    """The result of "minimax_h3:base/video.generate", with `formats.image`."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class MinimaxH3BaseVideoGenerateAudioResult(Result):
    """The result of "minimax_h3:base/video.generate", with `formats.audio`."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class MinimaxH3Ref2vaVideoGenerateInputs(TypedDict):
    """The inputs of "minimax_h3:ref2va/video.generate"."""

    audios: NotRequired[list[Media]]
    guideAudios: NotRequired[list[GuideMedia]]
    guideImages: NotRequired[list[GuideMedia]]
    height: int
    images: NotRequired[list[Media]]
    prompt: str
    videos: NotRequired[list[VideoInput]]
    width: int


class MinimaxH3Ref2vaVideoGenerateParams(TypedDict, total=False):
    """The params of "minimax_h3:ref2va/video.generate"; an absent key takes the default."""

    cfgScale: float
    duration: float
    eta: float
    fps: int
    length: int
    refImageSize: Literal["match", "max"]
    sampler: Literal["euler", "euler_a", "heun", "dpm2", "dpm++2s_a", "dpm++2m", "dpm++2mv2", "ipndm", "ipndm_v", "lcm", "ddim_trailing", "tcd", "res_multistep", "res_2s", "er_sde", "euler_cfg_pp", "euler_ge", "lms"]
    scheduler: Literal["discrete", "karras", "exponential", "sgm_uniform", "simple", "smoothstep", "kl_optimal", "lcm", "bong_tangent", "ltx2", "logit_normal", "flux2", "flux", "beta", "llada_image"]
    seed: int
    shift: float
    steps: int


class MinimaxH3Ref2vaVideoGenerateComponents(TypedDict, total=False):
    """The components of "minimax_h3:ref2va/video.generate"; an absent key takes the default."""

    audioVae: Component
    diffusionModel: ComponentWithLoras
    llm: ComponentWithLoras
    vae: Component


class MinimaxH3Ref2vaVideoGenerateModel(TypedDict):
    """The kind "minimax_h3:ref2va/video.generate", with the components that replace its defaults."""

    kind: Literal["minimax_h3:ref2va/video.generate"]
    components: NotRequired[MinimaxH3Ref2vaVideoGenerateComponents]


class MinimaxH3Ref2vaVideoGenerateResult(Result):
    """The result of "minimax_h3:ref2va/video.generate", with `formats.video` or no `formats`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class MinimaxH3Ref2vaVideoGenerateVideoFramesResult(MinimaxH3Ref2vaVideoGenerateResult):
    """The result of "minimax_h3:ref2va/video.generate", with `formats.frames`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class MinimaxH3Ref2vaVideoGenerateFramesResult(Result):
    """The result of "minimax_h3:ref2va/video.generate", with `formats.images`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class MinimaxH3Ref2vaVideoGenerateFrameResult(Result):
    """The result of "minimax_h3:ref2va/video.generate", with `formats.image`."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class MinimaxH3Ref2vaVideoGenerateAudioResult(Result):
    """The result of "minimax_h3:ref2va/video.generate", with `formats.audio`."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class MinimaxH3Ref2vaBaseVideoGenerateInputs(TypedDict):
    """The inputs of "minimax_h3:ref2va_base/video.generate"."""

    audios: NotRequired[list[Media]]
    guideAudios: NotRequired[list[GuideMedia]]
    guideImages: NotRequired[list[GuideMedia]]
    height: int
    images: NotRequired[list[Media]]
    prompt: str
    videos: NotRequired[list[VideoInput]]
    width: int


class MinimaxH3Ref2vaBaseVideoGenerateParams(TypedDict, total=False):
    """The params of "minimax_h3:ref2va_base/video.generate"; an absent key takes the default."""

    cfgScale: float
    duration: float
    eta: float
    fps: int
    length: int
    refImageSize: Literal["match", "max"]
    sampler: Literal["euler", "euler_a", "heun", "dpm2", "dpm++2s_a", "dpm++2m", "dpm++2mv2", "ipndm", "ipndm_v", "lcm", "ddim_trailing", "tcd", "res_multistep", "res_2s", "er_sde", "euler_cfg_pp", "euler_ge", "lms"]
    scheduler: Literal["discrete", "karras", "exponential", "sgm_uniform", "simple", "smoothstep", "kl_optimal", "lcm", "bong_tangent", "ltx2", "logit_normal", "flux2", "flux", "beta", "llada_image"]
    seed: int
    shift: float
    steps: int


class MinimaxH3Ref2vaBaseVideoGenerateComponents(TypedDict, total=False):
    """The components of "minimax_h3:ref2va_base/video.generate"; an absent key takes the default."""

    audioVae: Component
    diffusionModel: ComponentWithLoras
    llm: ComponentWithLoras
    vae: Component


class MinimaxH3Ref2vaBaseVideoGenerateModel(TypedDict):
    """The kind "minimax_h3:ref2va_base/video.generate", with the components that replace its defaults."""

    kind: Literal["minimax_h3:ref2va_base/video.generate"]
    components: NotRequired[MinimaxH3Ref2vaBaseVideoGenerateComponents]


class MinimaxH3Ref2vaBaseVideoGenerateResult(Result):
    """The result of "minimax_h3:ref2va_base/video.generate", with `formats.video` or no `formats`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class MinimaxH3Ref2vaBaseVideoGenerateVideoFramesResult(MinimaxH3Ref2vaBaseVideoGenerateResult):
    """The result of "minimax_h3:ref2va_base/video.generate", with `formats.frames`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class MinimaxH3Ref2vaBaseVideoGenerateFramesResult(Result):
    """The result of "minimax_h3:ref2va_base/video.generate", with `formats.images`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class MinimaxH3Ref2vaBaseVideoGenerateFrameResult(Result):
    """The result of "minimax_h3:ref2va_base/video.generate", with `formats.image`."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class MinimaxH3Ref2vaBaseVideoGenerateAudioResult(Result):
    """The result of "minimax_h3:ref2va_base/video.generate", with `formats.audio`."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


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


class MinimaxH3ImageImageEditModel(TypedDict):
    """The kind "minimax_h3_image/image.edit", with the components that replace its defaults."""

    kind: Literal["minimax_h3_image/image.edit"]
    components: NotRequired[MinimaxH3ImageImageEditComponents]


class MinimaxH3ImageImageEditResult(Result):
    """The result of "minimax_h3_image/image.edit"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class MinimaxMusic3AudioGenerateInputs(TypedDict):
    """The inputs of "minimax_music3/audio.generate"."""

    lyrics: str
    prompt: str


class MinimaxMusic3AudioGenerateParams(TypedDict, total=False):
    """The params of "minimax_music3/audio.generate"; an absent key takes the default."""

    arCfgScale: float
    cfgScale: float
    maxDuration: float
    seed: int
    steps: int
    topK: int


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


class MinimaxMusic3AudioGenerateModel(TypedDict):
    """The kind "minimax_music3/audio.generate", with the components that replace its defaults."""

    kind: Literal["minimax_music3/audio.generate"]
    components: NotRequired[MinimaxMusic3AudioGenerateComponents]


class MinimaxMusic3AudioGenerateResult(Result):
    """The result of "minimax_music3/audio.generate"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class Moge2ImageGeometryInputs(TypedDict):
    """The inputs of "moge2/image.geometry"."""

    images: list[Media]


class Moge2ImageGeometryParams(TypedDict, total=False):
    """The params of "moge2/image.geometry"; an absent key takes the default."""

    tokens: int


class Moge2ImageGeometryComponents(TypedDict, total=False):
    """The components of "moge2/image.geometry"; an absent key takes the default."""

    model: Component


class Moge2ImageGeometryModel(TypedDict):
    """The kind "moge2/image.geometry", with the components that replace its defaults."""

    kind: Literal["moge2/image.geometry"]
    components: NotRequired[Moge2ImageGeometryComponents]


class Moge2ImageGeometryResult(Result):
    """The result of "moge2/image.geometry"."""

    @property
    def depth(self) -> Raster:
        return cast(Raster, self["depth"])

    @property
    def intrinsics(self) -> Intrinsics:
        return cast(Intrinsics, self["intrinsics"])

    @property
    def mask(self) -> Image:
        return cast(Image, self["mask"])

    @property
    def normal(self) -> Raster:
        return cast(Raster, self["normal"])

    @property
    def points(self) -> Raster:
        return cast(Raster, self["points"])


class Moge3ImageGeometryInputs(TypedDict):
    """The inputs of "moge3/image.geometry"."""

    images: list[Media]


class Moge3ImageGeometryParams(TypedDict, total=False):
    """The params of "moge3/image.geometry"; an absent key takes the default."""

    refineSteps: int
    tokens: int


class Moge3ImageGeometryComponents(TypedDict, total=False):
    """The components of "moge3/image.geometry"; an absent key takes the default."""

    model: Component


class Moge3ImageGeometryModel(TypedDict):
    """The kind "moge3/image.geometry", with the components that replace its defaults."""

    kind: Literal["moge3/image.geometry"]
    components: NotRequired[Moge3ImageGeometryComponents]


class Moge3ImageGeometryResult(Result):
    """The result of "moge3/image.geometry"."""

    @property
    def depth(self) -> Raster:
        return cast(Raster, self["depth"])

    @property
    def intrinsics(self) -> Intrinsics:
        return cast(Intrinsics, self["intrinsics"])

    @property
    def mask(self) -> Image:
        return cast(Image, self["mask"])

    @property
    def normal(self) -> Raster:
        return cast(Raster, self["normal"])

    @property
    def points(self) -> Raster:
        return cast(Raster, self["points"])


class MossImageImageGenerateInputs(TypedDict):
    """The inputs of "moss_image/image.generate"."""

    height: int
    negativePrompt: NotRequired[str]
    prompt: str
    width: int


class MossImageImageGenerateParams(TypedDict, total=False):
    """The params of "moss_image/image.generate"; an absent key takes the default."""

    cfgScale: float
    eta: float
    sampler: Literal["euler", "euler_a", "heun", "dpm2", "dpm++2s_a", "dpm++2m", "dpm++2mv2", "ipndm", "ipndm_v", "lcm", "ddim_trailing", "tcd", "res_multistep", "res_2s", "er_sde", "euler_cfg_pp", "euler_ge", "lms"]
    scheduler: Literal["discrete", "karras", "exponential", "sgm_uniform", "simple", "smoothstep", "kl_optimal", "lcm", "bong_tangent", "ltx2", "logit_normal", "flux2", "flux", "beta", "llada_image"]
    seed: int
    shift: float
    steps: int


class MossImageImageGenerateComponents(TypedDict, total=False):
    """The components of "moss_image/image.generate"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    tokenizer: Component
    vae: Component


class MossImageImageGenerateModel(TypedDict):
    """The kind "moss_image/image.generate", with the components that replace its defaults."""

    kind: Literal["moss_image/image.generate"]
    components: NotRequired[MossImageImageGenerateComponents]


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
    shift: float
    steps: int


class MossSoundeffectAudioGenerateComponents(TypedDict, total=False):
    """The components of "moss_soundeffect/audio.generate"; an absent key takes the default."""

    model: Component


class MossSoundeffectAudioGenerateModel(TypedDict):
    """The kind "moss_soundeffect/audio.generate", with the components that replace its defaults."""

    kind: Literal["moss_soundeffect/audio.generate"]
    components: NotRequired[MossSoundeffectAudioGenerateComponents]


class MossSoundeffectAudioGenerateResult(Result):
    """The result of "moss_soundeffect/audio.generate"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class MossTranscribeDiarizeAudioTranscribeInputs(TypedDict):
    """The inputs of "moss_transcribe_diarize/audio.transcribe"."""

    audios: list[Media]


class MossTranscribeDiarizeAudioTranscribeParams(TypedDict, total=False):
    """The params of "moss_transcribe_diarize/audio.transcribe"; an absent key takes the default."""

    maxTokens: int


class MossTranscribeDiarizeAudioTranscribeComponents(TypedDict, total=False):
    """The components of "moss_transcribe_diarize/audio.transcribe"; an absent key takes the default."""

    model: Component


class MossTranscribeDiarizeAudioTranscribeModel(TypedDict):
    """The kind "moss_transcribe_diarize/audio.transcribe", with the components that replace its defaults."""

    kind: Literal["moss_transcribe_diarize/audio.transcribe"]
    components: NotRequired[MossTranscribeDiarizeAudioTranscribeComponents]


class MossTranscribeDiarizeAudioTranscribeResult(Result):
    """The result of "moss_transcribe_diarize/audio.transcribe"."""

    @property
    def transcript(self) -> Transcript:
        return cast(Transcript, self["transcript"])


class NafnetImageEnhanceInputs(TypedDict):
    """The inputs of "nafnet/image.enhance"."""

    images: list[Media]


class NafnetImageEnhanceParams(TypedDict, total=False):
    """The params of "nafnet/image.enhance"; an absent key takes the default."""



class NafnetImageEnhanceComponents(TypedDict, total=False):
    """The components of "nafnet/image.enhance"; an absent key takes the default."""

    model: Component


class NafnetImageEnhanceModel(TypedDict):
    """The kind "nafnet/image.enhance", with the components that replace its defaults."""

    kind: Literal["nafnet/image.enhance"]
    components: NotRequired[NafnetImageEnhanceComponents]


class NafnetImageEnhanceResult(Result):
    """The result of "nafnet/image.enhance"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class NafnetDeblurImageEnhanceInputs(TypedDict):
    """The inputs of "nafnet:deblur/image.enhance"."""

    images: list[Media]


class NafnetDeblurImageEnhanceParams(TypedDict, total=False):
    """The params of "nafnet:deblur/image.enhance"; an absent key takes the default."""



class NafnetDeblurImageEnhanceComponents(TypedDict, total=False):
    """The components of "nafnet:deblur/image.enhance"; an absent key takes the default."""

    model: Component


class NafnetDeblurImageEnhanceModel(TypedDict):
    """The kind "nafnet:deblur/image.enhance", with the components that replace its defaults."""

    kind: Literal["nafnet:deblur/image.enhance"]
    components: NotRequired[NafnetDeblurImageEnhanceComponents]


class NafnetDeblurImageEnhanceResult(Result):
    """The result of "nafnet:deblur/image.enhance"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class Qwen3AsrAudioTranscribeInputs(TypedDict):
    """The inputs of "qwen3_asr/audio.transcribe"."""

    audios: list[Media]


class Qwen3AsrAudioTranscribeParams(TypedDict, total=False):
    """The params of "qwen3_asr/audio.transcribe"; an absent key takes the default."""

    language: Literal["ar", "cs", "da", "de", "el", "en", "es", "fa", "fi", "fil", "fr", "hi", "hu", "id", "it", "ja", "ko", "mk", "ms", "nl", "pl", "pt", "ro", "ru", "sv", "th", "tr", "vi", "yue", "zh"]
    maxTokens: int
    timestamps: bool


class Qwen3AsrAudioTranscribeComponents(TypedDict, total=False):
    """The components of "qwen3_asr/audio.transcribe"; an absent key takes the default."""

    aligner: Component
    model: Component


class Qwen3AsrAudioTranscribeModel(TypedDict):
    """The kind "qwen3_asr/audio.transcribe", with the components that replace its defaults."""

    kind: Literal["qwen3_asr/audio.transcribe"]
    components: NotRequired[Qwen3AsrAudioTranscribeComponents]


class Qwen3AsrAudioTranscribeResult(Result):
    """The result of "qwen3_asr/audio.transcribe"."""

    @property
    def transcript(self) -> Transcript:
        return cast(Transcript, self["transcript"])


class Qwen3TtsAudioSpeechInputs(TypedDict):
    """The inputs of "qwen3_tts/audio.speech"."""

    prompt: str
    references: list[VoiceReference]


class Qwen3TtsAudioSpeechParams(TypedDict, total=False):
    """The params of "qwen3_tts/audio.speech"; an absent key takes the default."""

    language: Literal["auto", "zh", "en", "ja", "ko", "de", "fr", "ru", "pt", "es", "it"]
    maxTokens: int
    repetitionPenalty: float
    seed: int
    subtalkerTemperature: float
    subtalkerTopK: int
    subtalkerTopP: float
    temperature: float
    topK: int
    topP: float


class Qwen3TtsAudioSpeechComponents(TypedDict, total=False):
    """The components of "qwen3_tts/audio.speech"; an absent key takes the default."""

    asr: Component
    model: Component


class Qwen3TtsAudioSpeechModel(TypedDict):
    """The kind "qwen3_tts/audio.speech", with the components that replace its defaults."""

    kind: Literal["qwen3_tts/audio.speech"]
    components: NotRequired[Qwen3TtsAudioSpeechComponents]


class Qwen3TtsAudioSpeechResult(Result):
    """The result of "qwen3_tts/audio.speech"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class Qwen3TtsVoicedesignAudioSpeechInputs(TypedDict):
    """The inputs of "qwen3_tts:voicedesign/audio.speech"."""

    instruct: str
    prompt: str


class Qwen3TtsVoicedesignAudioSpeechParams(TypedDict, total=False):
    """The params of "qwen3_tts:voicedesign/audio.speech"; an absent key takes the default."""

    language: Literal["auto", "zh", "en", "ja", "ko", "de", "fr", "ru", "pt", "es", "it"]
    maxTokens: int
    repetitionPenalty: float
    seed: int
    subtalkerTemperature: float
    subtalkerTopK: int
    subtalkerTopP: float
    temperature: float
    topK: int
    topP: float


class Qwen3TtsVoicedesignAudioSpeechComponents(TypedDict, total=False):
    """The components of "qwen3_tts:voicedesign/audio.speech"; an absent key takes the default."""

    model: Component


class Qwen3TtsVoicedesignAudioSpeechModel(TypedDict):
    """The kind "qwen3_tts:voicedesign/audio.speech", with the components that replace its defaults."""

    kind: Literal["qwen3_tts:voicedesign/audio.speech"]
    components: NotRequired[Qwen3TtsVoicedesignAudioSpeechComponents]


class Qwen3TtsVoicedesignAudioSpeechResult(Result):
    """The result of "qwen3_tts:voicedesign/audio.speech"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class QwenImage21ImageEditInputs(TypedDict):
    """The inputs of "qwen_image2_1/image.edit"."""

    height: int
    images: list[Media]
    negativePrompt: NotRequired[str]
    prompt: str
    width: int


class QwenImage21ImageEditParams(TypedDict, total=False):
    """The params of "qwen_image2_1/image.edit"; an absent key takes the default."""

    alpha: bool
    cfgScale: float
    eta: float
    sampler: Literal["euler", "euler_a", "heun", "dpm2", "dpm++2s_a", "dpm++2m", "dpm++2mv2", "ipndm", "ipndm_v", "lcm", "ddim_trailing", "tcd", "res_multistep", "res_2s", "er_sde", "euler_cfg_pp", "euler_ge", "lms"]
    scheduler: Literal["discrete", "karras", "exponential", "sgm_uniform", "simple", "smoothstep", "kl_optimal", "lcm", "bong_tangent", "ltx2", "logit_normal", "flux2", "flux", "beta", "llada_image"]
    seed: int
    shift: float
    steps: int


class QwenImage21ImageEditComponents(TypedDict, total=False):
    """The components of "qwen_image2_1/image.edit"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class QwenImage21ImageEditModel(TypedDict):
    """The kind "qwen_image2_1/image.edit", with the components that replace its defaults."""

    kind: Literal["qwen_image2_1/image.edit"]
    components: NotRequired[QwenImage21ImageEditComponents]


class QwenImage21ImageEditResult(Result):
    """The result of "qwen_image2_1/image.edit"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class QwenImage21ImageGenerateInputs(TypedDict):
    """The inputs of "qwen_image2_1/image.generate"."""

    height: int
    negativePrompt: NotRequired[str]
    prompt: str
    width: int


class QwenImage21ImageGenerateParams(TypedDict, total=False):
    """The params of "qwen_image2_1/image.generate"; an absent key takes the default."""

    alpha: bool
    cfgScale: float
    eta: float
    sampler: Literal["euler", "euler_a", "heun", "dpm2", "dpm++2s_a", "dpm++2m", "dpm++2mv2", "ipndm", "ipndm_v", "lcm", "ddim_trailing", "tcd", "res_multistep", "res_2s", "er_sde", "euler_cfg_pp", "euler_ge", "lms"]
    scheduler: Literal["discrete", "karras", "exponential", "sgm_uniform", "simple", "smoothstep", "kl_optimal", "lcm", "bong_tangent", "ltx2", "logit_normal", "flux2", "flux", "beta", "llada_image"]
    seed: int
    shift: float
    steps: int


class QwenImage21ImageGenerateComponents(TypedDict, total=False):
    """The components of "qwen_image2_1/image.generate"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class QwenImage21ImageGenerateModel(TypedDict):
    """The kind "qwen_image2_1/image.generate", with the components that replace its defaults."""

    kind: Literal["qwen_image2_1/image.generate"]
    components: NotRequired[QwenImage21ImageGenerateComponents]


class QwenImage21ImageGenerateResult(Result):
    """The result of "qwen_image2_1/image.generate"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class RealCuganImageUpscaleInputs(TypedDict):
    """The inputs of "real_cugan/image.upscale"."""

    images: list[Media]


class RealCuganImageUpscaleParams(TypedDict, total=False):
    """The params of "real_cugan/image.upscale"; an absent key takes the default."""



class RealCuganImageUpscaleComponents(TypedDict, total=False):
    """The components of "real_cugan/image.upscale"; an absent key takes the default."""

    model: Component


class RealCuganImageUpscaleModel(TypedDict):
    """The kind "real_cugan/image.upscale", with the components that replace its defaults."""

    kind: Literal["real_cugan/image.upscale"]
    components: NotRequired[RealCuganImageUpscaleComponents]


class RealCuganImageUpscaleResult(Result):
    """The result of "real_cugan/image.upscale"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class RealesrganImageUpscaleInputs(TypedDict):
    """The inputs of "realesrgan/image.upscale"."""

    images: list[Media]


class RealesrganImageUpscaleParams(TypedDict, total=False):
    """The params of "realesrgan/image.upscale"; an absent key takes the default."""



class RealesrganImageUpscaleComponents(TypedDict, total=False):
    """The components of "realesrgan/image.upscale"; an absent key takes the default."""

    model: Component


class RealesrganImageUpscaleModel(TypedDict):
    """The kind "realesrgan/image.upscale", with the components that replace its defaults."""

    kind: Literal["realesrgan/image.upscale"]
    components: NotRequired[RealesrganImageUpscaleComponents]


class RealesrganImageUpscaleResult(Result):
    """The result of "realesrgan/image.upscale"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class RealesrganAnimevideov3ImageUpscaleInputs(TypedDict):
    """The inputs of "realesrgan:animevideov3/image.upscale"."""

    images: list[Media]


class RealesrganAnimevideov3ImageUpscaleParams(TypedDict, total=False):
    """The params of "realesrgan:animevideov3/image.upscale"; an absent key takes the default."""



class RealesrganAnimevideov3ImageUpscaleComponents(TypedDict, total=False):
    """The components of "realesrgan:animevideov3/image.upscale"; an absent key takes the default."""

    model: Component


class RealesrganAnimevideov3ImageUpscaleModel(TypedDict):
    """The kind "realesrgan:animevideov3/image.upscale", with the components that replace its defaults."""

    kind: Literal["realesrgan:animevideov3/image.upscale"]
    components: NotRequired[RealesrganAnimevideov3ImageUpscaleComponents]


class RealesrganAnimevideov3ImageUpscaleResult(Result):
    """The result of "realesrgan:animevideov3/image.upscale"."""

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


class RelayVsrVideoUpscaleModel(TypedDict):
    """The kind "relay_vsr/video.upscale", with the components that replace its defaults."""

    kind: Literal["relay_vsr/video.upscale"]
    components: NotRequired[RelayVsrVideoUpscaleComponents]


class RelayVsrVideoUpscaleResult(Result):
    """The result of "relay_vsr/video.upscale", with `formats.video` or no `formats`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class RelayVsrVideoUpscaleVideoFramesResult(RelayVsrVideoUpscaleResult):
    """The result of "relay_vsr/video.upscale", with `formats.frames`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class RelayVsrVideoUpscaleFramesResult(Result):
    """The result of "relay_vsr/video.upscale", with `formats.images`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class RelayVsrVideoUpscaleFrameResult(Result):
    """The result of "relay_vsr/video.upscale", with `formats.image`."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class RelayVsrVideoUpscaleAudioResult(Result):
    """The result of "relay_vsr/video.upscale", with `formats.audio`."""

    @property
    def audio(self) -> Audio | None:
        return cast(Audio | None, self.get("audio"))


class RfDetrImageDetectInputs(TypedDict):
    """The inputs of "rf_detr/image.detect"."""

    images: list[Media]


class RfDetrImageDetectParams(TypedDict, total=False):
    """The params of "rf_detr/image.detect"; an absent key takes the default."""

    scoreThreshold: float


class RfDetrImageDetectComponents(TypedDict, total=False):
    """The components of "rf_detr/image.detect"; an absent key takes the default."""

    model: Component


class RfDetrImageDetectModel(TypedDict):
    """The kind "rf_detr/image.detect", with the components that replace its defaults."""

    kind: Literal["rf_detr/image.detect"]
    components: NotRequired[RfDetrImageDetectComponents]


class RfDetrImageDetectResult(Result):
    """The result of "rf_detr/image.detect"."""

    @property
    def detections(self) -> Detections:
        return cast(Detections, self["detections"])


class RfDetrVideoTrackInputs(TypedDict):
    """The inputs of "rf_detr/video.track"."""

    videos: list[VideoInput]


class RfDetrVideoTrackParams(TypedDict, total=False):
    """The params of "rf_detr/video.track"; an absent key takes the default."""

    cuts: list[int]
    maxLostFrames: int
    scoreThreshold: float


class RfDetrVideoTrackComponents(TypedDict, total=False):
    """The components of "rf_detr/video.track"; an absent key takes the default."""

    model: Component


class RfDetrVideoTrackModel(TypedDict):
    """The kind "rf_detr/video.track", with the components that replace its defaults."""

    kind: Literal["rf_detr/video.track"]
    components: NotRequired[RfDetrVideoTrackComponents]


class RfDetrVideoTrackResult(Result):
    """The result of "rf_detr/video.track"."""

    @property
    def tracks(self) -> Tracks:
        return cast(Tracks, self["tracks"])


class RifeVideoInterpolateInputs(TypedDict):
    """The inputs of "rife/video.interpolate"."""

    videos: list[VideoInput]


class RifeVideoInterpolateParams(TypedDict, total=False):
    """The params of "rife/video.interpolate"; an absent key takes the default."""

    cuts: list[int]


class RifeVideoInterpolateComponents(TypedDict, total=False):
    """The components of "rife/video.interpolate"; an absent key takes the default."""

    model: Component


class RifeVideoInterpolateModel(TypedDict):
    """The kind "rife/video.interpolate", with the components that replace its defaults."""

    kind: Literal["rife/video.interpolate"]
    components: NotRequired[RifeVideoInterpolateComponents]


class RifeVideoInterpolateResult(Result):
    """The result of "rife/video.interpolate", with `formats.video` or no `formats`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class RifeVideoInterpolateVideoFramesResult(RifeVideoInterpolateResult):
    """The result of "rife/video.interpolate", with `formats.frames`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class RifeVideoInterpolateFramesResult(Result):
    """The result of "rife/video.interpolate", with `formats.images`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class RifeVideoInterpolateFrameResult(Result):
    """The result of "rife/video.interpolate", with `formats.image`."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class RifeVideoInterpolateAudioResult(Result):
    """The result of "rife/video.interpolate", with `formats.audio`."""

    @property
    def audio(self) -> Audio | None:
        return cast(Audio | None, self.get("audio"))


class RtmwImagePoseInputs(TypedDict):
    """The inputs of "rtmw/image.pose"."""

    images: list[Media]


class RtmwImagePoseParams(TypedDict, total=False):
    """The params of "rtmw/image.pose"; an absent key takes the default."""

    boxes: list[Box]
    drawBody: bool
    drawFace: bool
    drawHands: bool
    scoreThreshold: float


class RtmwImagePoseComponents(TypedDict, total=False):
    """The components of "rtmw/image.pose"; an absent key takes the default."""

    model: Component


class RtmwImagePoseModel(TypedDict):
    """The kind "rtmw/image.pose", with the components that replace its defaults."""

    kind: Literal["rtmw/image.pose"]
    components: NotRequired[RtmwImagePoseComponents]


class RtmwImagePoseResult(Result):
    """The result of "rtmw/image.pose"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])

    @property
    def poses(self) -> Poses:
        return cast(Poses, self["poses"])


class SamImageSegmentInputs(TypedDict):
    """The inputs of "sam/image.segment"."""

    images: list[Media]


class SamImageSegmentParams(TypedDict, total=False):
    """The params of "sam/image.segment"; an absent key takes the default."""

    box: Box
    points: list[Point]


class SamImageSegmentComponents(TypedDict, total=False):
    """The components of "sam/image.segment"; an absent key takes the default."""

    model: Component


class SamImageSegmentModel(TypedDict):
    """The kind "sam/image.segment", with the components that replace its defaults."""

    kind: Literal["sam/image.segment"]
    components: NotRequired[SamImageSegmentComponents]


class SamImageSegmentResult(Result):
    """The result of "sam/image.segment"."""

    @property
    def mask(self) -> Image:
        return cast(Image, self["mask"])


class Sam21ImageSegmentInputs(TypedDict):
    """The inputs of "sam2_1/image.segment"."""

    images: list[Media]


class Sam21ImageSegmentParams(TypedDict, total=False):
    """The params of "sam2_1/image.segment"; an absent key takes the default."""

    box: Box
    points: list[Point]


class Sam21ImageSegmentComponents(TypedDict, total=False):
    """The components of "sam2_1/image.segment"; an absent key takes the default."""

    model: Component


class Sam21ImageSegmentModel(TypedDict):
    """The kind "sam2_1/image.segment", with the components that replace its defaults."""

    kind: Literal["sam2_1/image.segment"]
    components: NotRequired[Sam21ImageSegmentComponents]


class Sam21ImageSegmentResult(Result):
    """The result of "sam2_1/image.segment"."""

    @property
    def mask(self) -> Image:
        return cast(Image, self["mask"])


class Sam21VideoSegmentInputs(TypedDict):
    """The inputs of "sam2_1/video.segment"."""

    videos: list[VideoInput]


class Sam21VideoSegmentParams(TypedDict, total=False):
    """The params of "sam2_1/video.segment"; an absent key takes the default."""

    box: Box
    points: list[Point]


class Sam21VideoSegmentComponents(TypedDict, total=False):
    """The components of "sam2_1/video.segment"; an absent key takes the default."""

    model: Component


class Sam21VideoSegmentModel(TypedDict):
    """The kind "sam2_1/video.segment", with the components that replace its defaults."""

    kind: Literal["sam2_1/video.segment"]
    components: NotRequired[Sam21VideoSegmentComponents]


class Sam21VideoSegmentResult(Result):
    """The result of "sam2_1/video.segment", with `formats.video` or no `formats`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class Sam21VideoSegmentVideoFramesResult(Sam21VideoSegmentResult):
    """The result of "sam2_1/video.segment", with `formats.frames`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class Sam21VideoSegmentFramesResult(Result):
    """The result of "sam2_1/video.segment", with `formats.images`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class Sam21VideoSegmentFrameResult(Result):
    """The result of "sam2_1/video.segment", with `formats.image`."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class Sam3ImageSegmentInputs(TypedDict):
    """The inputs of "sam3/image.segment"."""

    images: list[Media]
    prompt: str


class Sam3ImageSegmentParams(TypedDict, total=False):
    """The params of "sam3/image.segment"; an absent key takes the default."""

    scoreThreshold: float


class Sam3ImageSegmentComponents(TypedDict, total=False):
    """The components of "sam3/image.segment"; an absent key takes the default."""

    model: Component


class Sam3ImageSegmentModel(TypedDict):
    """The kind "sam3/image.segment", with the components that replace its defaults."""

    kind: Literal["sam3/image.segment"]
    components: NotRequired[Sam3ImageSegmentComponents]


class Sam3ImageSegmentResult(Result):
    """The result of "sam3/image.segment"."""

    @property
    def detections(self) -> Detections:
        return cast(Detections, self["detections"])

    @property
    def masks(self) -> Images | None:
        return cast(Images | None, self.get("masks"))


class Sam31ImageSegmentInputs(TypedDict):
    """The inputs of "sam3_1/image.segment"."""

    images: list[Media]
    prompt: str


class Sam31ImageSegmentParams(TypedDict, total=False):
    """The params of "sam3_1/image.segment"; an absent key takes the default."""

    scoreThreshold: float


class Sam31ImageSegmentComponents(TypedDict, total=False):
    """The components of "sam3_1/image.segment"; an absent key takes the default."""

    model: Component


class Sam31ImageSegmentModel(TypedDict):
    """The kind "sam3_1/image.segment", with the components that replace its defaults."""

    kind: Literal["sam3_1/image.segment"]
    components: NotRequired[Sam31ImageSegmentComponents]


class Sam31ImageSegmentResult(Result):
    """The result of "sam3_1/image.segment"."""

    @property
    def detections(self) -> Detections:
        return cast(Detections, self["detections"])

    @property
    def masks(self) -> Images | None:
        return cast(Images | None, self.get("masks"))


class Sam31VideoSegmentInputs(TypedDict):
    """The inputs of "sam3_1/video.segment"."""

    prompt: str
    videos: list[VideoInput]


class Sam31VideoSegmentParams(TypedDict, total=False):
    """The params of "sam3_1/video.segment"; an absent key takes the default."""

    memoryHistory: int
    pointerHistory: int
    scoreThreshold: float


class Sam31VideoSegmentComponents(TypedDict, total=False):
    """The components of "sam3_1/video.segment"; an absent key takes the default."""

    model: Component


class Sam31VideoSegmentModel(TypedDict):
    """The kind "sam3_1/video.segment", with the components that replace its defaults."""

    kind: Literal["sam3_1/video.segment"]
    components: NotRequired[Sam31VideoSegmentComponents]


class Sam31VideoSegmentResult(Result):
    """The result of "sam3_1/video.segment", with `formats.video` or no `formats`."""

    @property
    def tracks(self) -> Tracks:
        return cast(Tracks, self["tracks"])

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class Sam31VideoSegmentVideoFramesResult(Sam31VideoSegmentResult):
    """The result of "sam3_1/video.segment", with `formats.frames`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class Sam31VideoSegmentFramesResult(Result):
    """The result of "sam3_1/video.segment", with `formats.images`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])

    @property
    def tracks(self) -> Tracks:
        return cast(Tracks, self["tracks"])


class Sam31VideoSegmentFrameResult(Result):
    """The result of "sam3_1/video.segment", with `formats.image`."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])

    @property
    def tracks(self) -> Tracks:
        return cast(Tracks, self["tracks"])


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


class Seedvr2VideoUpscaleModel(TypedDict):
    """The kind "seedvr2/video.upscale", with the components that replace its defaults."""

    kind: Literal["seedvr2/video.upscale"]
    components: NotRequired[Seedvr2VideoUpscaleComponents]


class Seedvr2VideoUpscaleResult(Result):
    """The result of "seedvr2/video.upscale", with `formats.video` or no `formats`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class Seedvr2VideoUpscaleVideoFramesResult(Seedvr2VideoUpscaleResult):
    """The result of "seedvr2/video.upscale", with `formats.frames`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class Seedvr2VideoUpscaleFramesResult(Result):
    """The result of "seedvr2/video.upscale", with `formats.images`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class Seedvr2VideoUpscaleFrameResult(Result):
    """The result of "seedvr2/video.upscale", with `formats.image`."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class Seedvr2VideoUpscaleAudioResult(Result):
    """The result of "seedvr2/video.upscale", with `formats.audio`."""

    @property
    def audio(self) -> Audio | None:
        return cast(Audio | None, self.get("audio"))


class SidonAudioEnhanceInputs(TypedDict):
    """The inputs of "sidon/audio.enhance"."""

    audios: list[Media]


class SidonAudioEnhanceParams(TypedDict, total=False):
    """The params of "sidon/audio.enhance"; an absent key takes the default."""



class SidonAudioEnhanceComponents(TypedDict, total=False):
    """The components of "sidon/audio.enhance"; an absent key takes the default."""

    model: Component


class SidonAudioEnhanceModel(TypedDict):
    """The kind "sidon/audio.enhance", with the components that replace its defaults."""

    kind: Literal["sidon/audio.enhance"]
    components: NotRequired[SidonAudioEnhanceComponents]


class SidonAudioEnhanceResult(Result):
    """The result of "sidon/audio.enhance"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class Siglip2ImageEmbedInputs(TypedDict):
    """The inputs of "siglip2/image.embed"."""

    images: list[Media]


class Siglip2ImageEmbedParams(TypedDict, total=False):
    """The params of "siglip2/image.embed"; an absent key takes the default."""



class Siglip2ImageEmbedComponents(TypedDict, total=False):
    """The components of "siglip2/image.embed"; an absent key takes the default."""

    model: Component


class Siglip2ImageEmbedModel(TypedDict):
    """The kind "siglip2/image.embed", with the components that replace its defaults."""

    kind: Literal["siglip2/image.embed"]
    components: NotRequired[Siglip2ImageEmbedComponents]


class Siglip2ImageEmbedResult(Result):
    """The result of "siglip2/image.embed"."""

    @property
    def embedding(self) -> Embedding:
        return cast(Embedding, self["embedding"])


class Siglip2TextEmbedInputs(TypedDict):
    """The inputs of "siglip2/text.embed"."""

    prompt: str


class Siglip2TextEmbedParams(TypedDict, total=False):
    """The params of "siglip2/text.embed"; an absent key takes the default."""



class Siglip2TextEmbedComponents(TypedDict, total=False):
    """The components of "siglip2/text.embed"; an absent key takes the default."""

    model: Component


class Siglip2TextEmbedModel(TypedDict):
    """The kind "siglip2/text.embed", with the components that replace its defaults."""

    kind: Literal["siglip2/text.embed"]
    components: NotRequired[Siglip2TextEmbedComponents]


class Siglip2TextEmbedResult(Result):
    """The result of "siglip2/text.embed"."""

    @property
    def embedding(self) -> Embedding:
        return cast(Embedding, self["embedding"])


class StableAudioAudioGenerateInputs(TypedDict):
    """The inputs of "stable_audio/audio.generate"."""

    negativePrompt: NotRequired[str]
    prompt: str


class StableAudioAudioGenerateParams(TypedDict, total=False):
    """The params of "stable_audio/audio.generate"; an absent key takes the default."""

    apgScale: float
    cfgScale: float
    duration: float
    sampler: Literal["pingpong", "euler"]
    seed: int
    steps: int


class StableAudioAudioGenerateComponents(TypedDict, total=False):
    """The components of "stable_audio/audio.generate"; an absent key takes the default."""

    model: Component


class StableAudioAudioGenerateModel(TypedDict):
    """The kind "stable_audio/audio.generate", with the components that replace its defaults."""

    kind: Literal["stable_audio/audio.generate"]
    components: NotRequired[StableAudioAudioGenerateComponents]


class StableAudioAudioGenerateResult(Result):
    """The result of "stable_audio/audio.generate"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class Transnet2VideoShotsInputs(TypedDict):
    """The inputs of "transnet2/video.shots"."""

    videos: list[VideoInput]


class Transnet2VideoShotsParams(TypedDict, total=False):
    """The params of "transnet2/video.shots"; an absent key takes the default."""

    scoreThreshold: float


class Transnet2VideoShotsComponents(TypedDict, total=False):
    """The components of "transnet2/video.shots"; an absent key takes the default."""

    model: Component


class Transnet2VideoShotsModel(TypedDict):
    """The kind "transnet2/video.shots", with the components that replace its defaults."""

    kind: Literal["transnet2/video.shots"]
    components: NotRequired[Transnet2VideoShotsComponents]


class Transnet2VideoShotsResult(Result):
    """The result of "transnet2/video.shots"."""

    @property
    def shots(self) -> Shots:
        return cast(Shots, self["shots"])


class VideoDepthAnythingVideoGeometryInputs(TypedDict):
    """The inputs of "video_depth_anything/video.geometry"."""

    videos: list[VideoInput]


class VideoDepthAnythingVideoGeometryParams(TypedDict, total=False):
    """The params of "video_depth_anything/video.geometry"; an absent key takes the default."""

    inputSize: int


class VideoDepthAnythingVideoGeometryComponents(TypedDict, total=False):
    """The components of "video_depth_anything/video.geometry"; an absent key takes the default."""

    model: Component


class VideoDepthAnythingVideoGeometryModel(TypedDict):
    """The kind "video_depth_anything/video.geometry", with the components that replace its defaults."""

    kind: Literal["video_depth_anything/video.geometry"]
    components: NotRequired[VideoDepthAnythingVideoGeometryComponents]


class VideoDepthAnythingVideoGeometryResult(Result):
    """The result of "video_depth_anything/video.geometry", with `formats.video` or no `formats`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class VideoDepthAnythingVideoGeometryVideoFramesResult(VideoDepthAnythingVideoGeometryResult):
    """The result of "video_depth_anything/video.geometry", with `formats.frames`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class VideoDepthAnythingVideoGeometryFramesResult(Result):
    """The result of "video_depth_anything/video.geometry", with `formats.images`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class VideoDepthAnythingVideoGeometryFrameResult(Result):
    """The result of "video_depth_anything/video.geometry", with `formats.image`."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class VideoDepthAnythingVideoGeometryRasterResult(Result):
    """The result of "video_depth_anything/video.geometry", with `formats.raster`."""

    @property
    def depth(self) -> Raster:
        return cast(Raster, self["depth"])


class VideoDepthAnythingMetricVideoGeometryInputs(TypedDict):
    """The inputs of "video_depth_anything:metric/video.geometry"."""

    videos: list[VideoInput]


class VideoDepthAnythingMetricVideoGeometryParams(TypedDict, total=False):
    """The params of "video_depth_anything:metric/video.geometry"; an absent key takes the default."""

    inputSize: int


class VideoDepthAnythingMetricVideoGeometryComponents(TypedDict, total=False):
    """The components of "video_depth_anything:metric/video.geometry"; an absent key takes the default."""

    model: Component


class VideoDepthAnythingMetricVideoGeometryModel(TypedDict):
    """The kind "video_depth_anything:metric/video.geometry", with the components that replace its defaults."""

    kind: Literal["video_depth_anything:metric/video.geometry"]
    components: NotRequired[VideoDepthAnythingMetricVideoGeometryComponents]


class VideoDepthAnythingMetricVideoGeometryResult(Result):
    """The result of "video_depth_anything:metric/video.geometry", with `formats.video` or no `formats`."""

    @property
    def video(self) -> Video:
        return cast(Video, self["video"])


class VideoDepthAnythingMetricVideoGeometryVideoFramesResult(VideoDepthAnythingMetricVideoGeometryResult):
    """The result of "video_depth_anything:metric/video.geometry", with `formats.frames`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class VideoDepthAnythingMetricVideoGeometryFramesResult(Result):
    """The result of "video_depth_anything:metric/video.geometry", with `formats.images`."""

    @property
    def frames(self) -> Images:
        return cast(Images, self["frames"])


class VideoDepthAnythingMetricVideoGeometryFrameResult(Result):
    """The result of "video_depth_anything:metric/video.geometry", with `formats.image`."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class VideoDepthAnythingMetricVideoGeometryRasterResult(Result):
    """The result of "video_depth_anything:metric/video.geometry", with `formats.raster`."""

    @property
    def depth(self) -> Raster:
        return cast(Raster, self["depth"])


class VideomaeVideoClassifyInputs(TypedDict):
    """The inputs of "videomae/video.classify"."""

    videos: list[VideoInput]


class VideomaeVideoClassifyParams(TypedDict, total=False):
    """The params of "videomae/video.classify"; an absent key takes the default."""



class VideomaeVideoClassifyComponents(TypedDict, total=False):
    """The components of "videomae/video.classify"; an absent key takes the default."""

    model: Component


class VideomaeVideoClassifyModel(TypedDict):
    """The kind "videomae/video.classify", with the components that replace its defaults."""

    kind: Literal["videomae/video.classify"]
    components: NotRequired[VideomaeVideoClassifyComponents]


class VideomaeVideoClassifyResult(Result):
    """The result of "videomae/video.classify"."""

    @property
    def classes(self) -> Classes:
        return cast(Classes, self["classes"])


class VideoprismTextEmbedInputs(TypedDict):
    """The inputs of "videoprism/text.embed"."""

    prompt: str


class VideoprismTextEmbedParams(TypedDict, total=False):
    """The params of "videoprism/text.embed"; an absent key takes the default."""



class VideoprismTextEmbedComponents(TypedDict, total=False):
    """The components of "videoprism/text.embed"; an absent key takes the default."""

    model: Component


class VideoprismTextEmbedModel(TypedDict):
    """The kind "videoprism/text.embed", with the components that replace its defaults."""

    kind: Literal["videoprism/text.embed"]
    components: NotRequired[VideoprismTextEmbedComponents]


class VideoprismTextEmbedResult(Result):
    """The result of "videoprism/text.embed"."""

    @property
    def embedding(self) -> Embedding:
        return cast(Embedding, self["embedding"])


class VideoprismVideoEmbedInputs(TypedDict):
    """The inputs of "videoprism/video.embed"."""

    videos: list[VideoInput]


class VideoprismVideoEmbedParams(TypedDict, total=False):
    """The params of "videoprism/video.embed"; an absent key takes the default."""



class VideoprismVideoEmbedComponents(TypedDict, total=False):
    """The components of "videoprism/video.embed"; an absent key takes the default."""

    model: Component


class VideoprismVideoEmbedModel(TypedDict):
    """The kind "videoprism/video.embed", with the components that replace its defaults."""

    kind: Literal["videoprism/video.embed"]
    components: NotRequired[VideoprismVideoEmbedComponents]


class VideoprismVideoEmbedResult(Result):
    """The result of "videoprism/video.embed"."""

    @property
    def embedding(self) -> Embedding:
        return cast(Embedding, self["embedding"])


class VitmatteImageMatteInputs(TypedDict):
    """The inputs of "vitmatte/image.matte"."""

    images: list[Media]
    masks: list[Media]


class VitmatteImageMatteParams(TypedDict, total=False):
    """The params of "vitmatte/image.matte"; an absent key takes the default."""

    inputSize: int
    trimapRadius: int


class VitmatteImageMatteComponents(TypedDict, total=False):
    """The components of "vitmatte/image.matte"; an absent key takes the default."""

    model: Component


class VitmatteImageMatteModel(TypedDict):
    """The kind "vitmatte/image.matte", with the components that replace its defaults."""

    kind: Literal["vitmatte/image.matte"]
    components: NotRequired[VitmatteImageMatteComponents]


class VitmatteImageMatteResult(Result):
    """The result of "vitmatte/image.matte"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])

    @property
    def mask(self) -> Image:
        return cast(Image, self["mask"])


class VoiceIsolatorAudioEnhanceInputs(TypedDict):
    """The inputs of "voice_isolator/audio.enhance"."""

    audios: list[Media]


class VoiceIsolatorAudioEnhanceParams(TypedDict, total=False):
    """The params of "voice_isolator/audio.enhance"; an absent key takes the default."""



class VoiceIsolatorAudioEnhanceComponents(TypedDict, total=False):
    """The components of "voice_isolator/audio.enhance"; an absent key takes the default."""

    model: Component


class VoiceIsolatorAudioEnhanceModel(TypedDict):
    """The kind "voice_isolator/audio.enhance", with the components that replace its defaults."""

    kind: Literal["voice_isolator/audio.enhance"]
    components: NotRequired[VoiceIsolatorAudioEnhanceComponents]


class VoiceIsolatorAudioEnhanceResult(Result):
    """The result of "voice_isolator/audio.enhance"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class Voxcpm2AudioSpeechInputs(TypedDict):
    """The inputs of "voxcpm2/audio.speech"."""

    instruct: NotRequired[str]
    prompt: str
    references: NotRequired[list[VoiceReference]]


class Voxcpm2AudioSpeechParams(TypedDict, total=False):
    """The params of "voxcpm2/audio.speech"; an absent key takes the default."""

    cfgScale: float
    maxTokens: int
    seed: int
    steps: int


class Voxcpm2AudioSpeechComponents(TypedDict, total=False):
    """The components of "voxcpm2/audio.speech"; an absent key takes the default."""

    model: Component


class Voxcpm2AudioSpeechModel(TypedDict):
    """The kind "voxcpm2/audio.speech", with the components that replace its defaults."""

    kind: Literal["voxcpm2/audio.speech"]
    components: NotRequired[Voxcpm2AudioSpeechComponents]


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

    abcRepetitionPenalty: float
    abcTemperature: float
    abcTopK: int
    abcTopP: float
    bpm: int
    cfgScale: float
    lyricsCfgScale: float
    maxDuration: float
    mode: Literal["full", "melody"]
    seed: int
    semanticRepetitionPenalty: float
    semanticTemperature: float
    semanticTopK: int
    semanticTopP: float
    steps: int


class Yue2AudioGenerateComponents(TypedDict, total=False):
    """The components of "yue2/audio.generate"; an absent key takes the default."""

    generationConfig: Component
    model: Component
    modelConfig: Component
    tokenizer: Component
    vae: Component
    vaeConfig: Component


class Yue2AudioGenerateModel(TypedDict):
    """The kind "yue2/audio.generate", with the components that replace its defaults."""

    kind: Literal["yue2/audio.generate"]
    components: NotRequired[Yue2AudioGenerateComponents]


class Yue2AudioGenerateResult(Result):
    """The result of "yue2/audio.generate"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class YunetImageDetectFaceInputs(TypedDict):
    """The inputs of "yunet/image.detect_face"."""

    images: list[Media]


class YunetImageDetectFaceParams(TypedDict, total=False):
    """The params of "yunet/image.detect_face"; an absent key takes the default."""

    scoreThreshold: float


class YunetImageDetectFaceComponents(TypedDict, total=False):
    """The components of "yunet/image.detect_face"; an absent key takes the default."""

    model: Component


class YunetImageDetectFaceModel(TypedDict):
    """The kind "yunet/image.detect_face", with the components that replace its defaults."""

    kind: Literal["yunet/image.detect_face"]
    components: NotRequired[YunetImageDetectFaceComponents]


class YunetImageDetectFaceResult(Result):
    """The result of "yunet/image.detect_face"."""

    @property
    def faces(self) -> Faces:
        return cast(Faces, self["faces"])


class ZImageImageGenerateInputs(TypedDict):
    """The inputs of "z_image/image.generate"."""

    height: int
    prompt: str
    width: int


class ZImageImageGenerateParams(TypedDict, total=False):
    """The params of "z_image/image.generate"; an absent key takes the default."""

    cfgScale: float
    eta: float
    sampler: Literal["euler", "euler_a", "heun", "dpm2", "dpm++2s_a", "dpm++2m", "dpm++2mv2", "ipndm", "ipndm_v", "lcm", "ddim_trailing", "tcd", "res_multistep", "res_2s", "er_sde", "euler_cfg_pp", "euler_ge", "lms"]
    scheduler: Literal["discrete", "karras", "exponential", "sgm_uniform", "simple", "smoothstep", "kl_optimal", "lcm", "bong_tangent", "ltx2", "logit_normal", "flux2", "flux", "beta", "llada_image"]
    seed: int
    shift: float
    steps: int


class ZImageImageGenerateComponents(TypedDict, total=False):
    """The components of "z_image/image.generate"; an absent key takes the default."""

    diffusionModel: ComponentWithLoras
    llm: Component
    vae: Component


class ZImageImageGenerateModel(TypedDict):
    """The kind "z_image/image.generate", with the components that replace its defaults."""

    kind: Literal["z_image/image.generate"]
    components: NotRequired[ZImageImageGenerateComponents]


class ZImageImageGenerateResult(Result):
    """The result of "z_image/image.generate"."""

    @property
    def image(self) -> Image:
        return cast(Image, self["image"])


class Zonos2AudioSpeechInputs(TypedDict):
    """The inputs of "zonos2/audio.speech"."""

    prompt: str
    references: list[VoiceReference]


class Zonos2AudioSpeechParams(TypedDict, total=False):
    """The params of "zonos2/audio.speech"; an absent key takes the default."""

    accurateMode: bool
    cleanSpeakerBackground: bool
    maxTokens: int
    minP: float
    repetitionCodebooks: int
    repetitionPenalty: float
    repetitionWindow: int
    seed: int
    speakingRateBucket: int
    temperature: float
    topK: int
    topP: float


class Zonos2AudioSpeechComponents(TypedDict, total=False):
    """The components of "zonos2/audio.speech"; an absent key takes the default."""

    dac: Component
    model: Component
    speakerEncoder: Component


class Zonos2AudioSpeechModel(TypedDict):
    """The kind "zonos2/audio.speech", with the components that replace its defaults."""

    kind: Literal["zonos2/audio.speech"]
    components: NotRequired[Zonos2AudioSpeechComponents]


class Zonos2AudioSpeechResult(Result):
    """The result of "zonos2/audio.speech"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


class Zonos3AudioSpeechInputs(TypedDict):
    """The inputs of "zonos3/audio.speech"."""

    prompt: str
    references: NotRequired[list[VoiceReference]]


class Zonos3AudioSpeechParams(TypedDict, total=False):
    """The params of "zonos3/audio.speech"; an absent key takes the default."""

    cfgScale: float
    fmax: float
    language: Literal["en_us", "en_gb", "fr_fr", "de", "es", "it", "pt_br", "ja", "cmn", "ko"]
    loudness: float
    maxTokens: int
    minP: float
    repetitionCodebooks: int
    repetitionPenalty: float
    repetitionWindow: int
    seed: int
    speakingRate: float
    temperature: float
    topK: int
    topP: float


class Zonos3AudioSpeechComponents(TypedDict, total=False):
    """The components of "zonos3/audio.speech"; an absent key takes the default."""

    decoder: Component
    model: Component
    speakerEncoder: Component


class Zonos3AudioSpeechModel(TypedDict):
    """The kind "zonos3/audio.speech", with the components that replace its defaults."""

    kind: Literal["zonos3/audio.speech"]
    components: NotRequired[Zonos3AudioSpeechComponents]


class Zonos3AudioSpeechResult(Result):
    """The result of "zonos3/audio.speech"."""

    @property
    def audio(self) -> Audio:
        return cast(Audio, self["audio"])


Model = AceStepAudioGenerateModel | AnimaImageGenerateModel | AnylineImageLineartModel | BeatThisAudioBeatsModel | Ben2ImageMatteModel | BirefnetImageMatteModel | BirefnetMattingImageMatteModel | BsRoformerAudioSeparateModel | CohereAsr2AudioTranscribeModel | Cotracker3VideoTrackPointsModel | DdcolorImageColorizeModel | DepthAnything3ImageGeometryModel | DepthAnything3VideoVideoReconstructModel | Dinov2ImageEmbedModel | DwposeImagePoseModel | FgtVideoInpaintModel | Fibo2ImageEditModel | Fibo2ImageGenerateModel | FishDrama3AudioSpeechModel | Flux3ImageEditModel | Flux3ImageGenerateModel | GitImageCaptionModel | GitVatexVideoCaptionModel | HtdemucsAudioSeparateModel | Ideogram4ImageGenerateModel | IrodoriTtsAudioSpeechModel | KandinskyImagesrImageUpscaleModel | Krea2ImageGenerateModel | LamaImageInpaintModel | Ltx2VideoGenerateModel | Ltx2BaseVideoGenerateModel | MinimaxH3VideoGenerateModel | MinimaxH3BaseVideoGenerateModel | MinimaxH3Ref2vaVideoGenerateModel | MinimaxH3Ref2vaBaseVideoGenerateModel | MinimaxH3ImageImageEditModel | MinimaxMusic3AudioGenerateModel | Moge2ImageGeometryModel | Moge3ImageGeometryModel | MossImageImageGenerateModel | MossSoundeffectAudioGenerateModel | MossTranscribeDiarizeAudioTranscribeModel | NafnetImageEnhanceModel | NafnetDeblurImageEnhanceModel | Qwen3AsrAudioTranscribeModel | Qwen3TtsAudioSpeechModel | Qwen3TtsVoicedesignAudioSpeechModel | QwenImage21ImageEditModel | QwenImage21ImageGenerateModel | RealCuganImageUpscaleModel | RealesrganImageUpscaleModel | RealesrganAnimevideov3ImageUpscaleModel | RelayVsrVideoUpscaleModel | RfDetrImageDetectModel | RfDetrVideoTrackModel | RifeVideoInterpolateModel | RtmwImagePoseModel | SamImageSegmentModel | Sam21ImageSegmentModel | Sam21VideoSegmentModel | Sam3ImageSegmentModel | Sam31ImageSegmentModel | Sam31VideoSegmentModel | Seedvr2VideoUpscaleModel | SidonAudioEnhanceModel | Siglip2ImageEmbedModel | Siglip2TextEmbedModel | StableAudioAudioGenerateModel | Transnet2VideoShotsModel | VideoDepthAnythingVideoGeometryModel | VideoDepthAnythingMetricVideoGeometryModel | VideomaeVideoClassifyModel | VideoprismTextEmbedModel | VideoprismVideoEmbedModel | VitmatteImageMatteModel | VoiceIsolatorAudioEnhanceModel | Voxcpm2AudioSpeechModel | Yue2AudioGenerateModel | YunetImageDetectFaceModel | ZImageImageGenerateModel | Zonos2AudioSpeechModel | Zonos3AudioSpeechModel
"""A kind, with the components that replace its defaults."""

RESULTS: dict[str, tuple[type[Result], tuple[tuple[str, type[Result]], ...]]] = {
    "ace_step/audio.generate": (AceStepAudioGenerateResult, ()),
    "anima/image.generate": (AnimaImageGenerateResult, ()),
    "anyline/image.lineart": (AnylineImageLineartResult, ()),
    "beat_this/audio.beats": (BeatThisAudioBeatsResult, ()),
    "ben2/image.matte": (Ben2ImageMatteResult, ()),
    "birefnet/image.matte": (BirefnetImageMatteResult, ()),
    "birefnet:matting/image.matte": (BirefnetMattingImageMatteResult, ()),
    "bs_roformer/audio.separate": (BsRoformerAudioSeparateResult, ()),
    "cohere_asr2/audio.transcribe": (CohereAsr2AudioTranscribeResult, ()),
    "cotracker3/video.track_points": (Cotracker3VideoTrackPointsResult, ()),
    "ddcolor/image.colorize": (DdcolorImageColorizeResult, ()),
    "depth_anything3/image.geometry": (DepthAnything3ImageGeometryResult, ()),
    "depth_anything3:video/video.reconstruct": (DepthAnything3VideoVideoReconstructResult, ()),
    "dinov2/image.embed": (Dinov2ImageEmbedResult, ()),
    "dwpose/image.pose": (DwposeImagePoseResult, ()),
    "fgt/video.inpaint": (FgtVideoInpaintResult, (("frames", FgtVideoInpaintVideoFramesResult), ("images", FgtVideoInpaintFramesResult), ("image", FgtVideoInpaintFrameResult), ("audio", FgtVideoInpaintAudioResult),)),
    "fibo2/image.edit": (Fibo2ImageEditResult, ()),
    "fibo2/image.generate": (Fibo2ImageGenerateResult, ()),
    "fish_drama3/audio.speech": (FishDrama3AudioSpeechResult, ()),
    "flux3/image.edit": (Flux3ImageEditResult, ()),
    "flux3/image.generate": (Flux3ImageGenerateResult, ()),
    "git/image.caption": (GitImageCaptionResult, ()),
    "git:vatex/video.caption": (GitVatexVideoCaptionResult, ()),
    "htdemucs/audio.separate": (HtdemucsAudioSeparateResult, ()),
    "ideogram4/image.generate": (Ideogram4ImageGenerateResult, ()),
    "irodori_tts/audio.speech": (IrodoriTtsAudioSpeechResult, ()),
    "kandinsky_imagesr/image.upscale": (KandinskyImagesrImageUpscaleResult, ()),
    "krea2/image.generate": (Krea2ImageGenerateResult, ()),
    "lama/image.inpaint": (LamaImageInpaintResult, ()),
    "ltx2/video.generate": (Ltx2VideoGenerateResult, (("frames", Ltx2VideoGenerateVideoFramesResult), ("images", Ltx2VideoGenerateFramesResult), ("image", Ltx2VideoGenerateFrameResult), ("audio", Ltx2VideoGenerateAudioResult),)),
    "ltx2:base/video.generate": (Ltx2BaseVideoGenerateResult, (("frames", Ltx2BaseVideoGenerateVideoFramesResult), ("images", Ltx2BaseVideoGenerateFramesResult), ("image", Ltx2BaseVideoGenerateFrameResult), ("audio", Ltx2BaseVideoGenerateAudioResult),)),
    "minimax_h3/video.generate": (MinimaxH3VideoGenerateResult, (("frames", MinimaxH3VideoGenerateVideoFramesResult), ("images", MinimaxH3VideoGenerateFramesResult), ("image", MinimaxH3VideoGenerateFrameResult), ("audio", MinimaxH3VideoGenerateAudioResult),)),
    "minimax_h3:base/video.generate": (MinimaxH3BaseVideoGenerateResult, (("frames", MinimaxH3BaseVideoGenerateVideoFramesResult), ("images", MinimaxH3BaseVideoGenerateFramesResult), ("image", MinimaxH3BaseVideoGenerateFrameResult), ("audio", MinimaxH3BaseVideoGenerateAudioResult),)),
    "minimax_h3:ref2va/video.generate": (MinimaxH3Ref2vaVideoGenerateResult, (("frames", MinimaxH3Ref2vaVideoGenerateVideoFramesResult), ("images", MinimaxH3Ref2vaVideoGenerateFramesResult), ("image", MinimaxH3Ref2vaVideoGenerateFrameResult), ("audio", MinimaxH3Ref2vaVideoGenerateAudioResult),)),
    "minimax_h3:ref2va_base/video.generate": (MinimaxH3Ref2vaBaseVideoGenerateResult, (("frames", MinimaxH3Ref2vaBaseVideoGenerateVideoFramesResult), ("images", MinimaxH3Ref2vaBaseVideoGenerateFramesResult), ("image", MinimaxH3Ref2vaBaseVideoGenerateFrameResult), ("audio", MinimaxH3Ref2vaBaseVideoGenerateAudioResult),)),
    "minimax_h3_image/image.edit": (MinimaxH3ImageImageEditResult, ()),
    "minimax_music3/audio.generate": (MinimaxMusic3AudioGenerateResult, ()),
    "moge2/image.geometry": (Moge2ImageGeometryResult, ()),
    "moge3/image.geometry": (Moge3ImageGeometryResult, ()),
    "moss_image/image.generate": (MossImageImageGenerateResult, ()),
    "moss_soundeffect/audio.generate": (MossSoundeffectAudioGenerateResult, ()),
    "moss_transcribe_diarize/audio.transcribe": (MossTranscribeDiarizeAudioTranscribeResult, ()),
    "nafnet/image.enhance": (NafnetImageEnhanceResult, ()),
    "nafnet:deblur/image.enhance": (NafnetDeblurImageEnhanceResult, ()),
    "qwen3_asr/audio.transcribe": (Qwen3AsrAudioTranscribeResult, ()),
    "qwen3_tts/audio.speech": (Qwen3TtsAudioSpeechResult, ()),
    "qwen3_tts:voicedesign/audio.speech": (Qwen3TtsVoicedesignAudioSpeechResult, ()),
    "qwen_image2_1/image.edit": (QwenImage21ImageEditResult, ()),
    "qwen_image2_1/image.generate": (QwenImage21ImageGenerateResult, ()),
    "real_cugan/image.upscale": (RealCuganImageUpscaleResult, ()),
    "realesrgan/image.upscale": (RealesrganImageUpscaleResult, ()),
    "realesrgan:animevideov3/image.upscale": (RealesrganAnimevideov3ImageUpscaleResult, ()),
    "relay_vsr/video.upscale": (RelayVsrVideoUpscaleResult, (("frames", RelayVsrVideoUpscaleVideoFramesResult), ("images", RelayVsrVideoUpscaleFramesResult), ("image", RelayVsrVideoUpscaleFrameResult), ("audio", RelayVsrVideoUpscaleAudioResult),)),
    "rf_detr/image.detect": (RfDetrImageDetectResult, ()),
    "rf_detr/video.track": (RfDetrVideoTrackResult, ()),
    "rife/video.interpolate": (RifeVideoInterpolateResult, (("frames", RifeVideoInterpolateVideoFramesResult), ("images", RifeVideoInterpolateFramesResult), ("image", RifeVideoInterpolateFrameResult), ("audio", RifeVideoInterpolateAudioResult),)),
    "rtmw/image.pose": (RtmwImagePoseResult, ()),
    "sam/image.segment": (SamImageSegmentResult, ()),
    "sam2_1/image.segment": (Sam21ImageSegmentResult, ()),
    "sam2_1/video.segment": (Sam21VideoSegmentResult, (("frames", Sam21VideoSegmentVideoFramesResult), ("images", Sam21VideoSegmentFramesResult), ("image", Sam21VideoSegmentFrameResult),)),
    "sam3/image.segment": (Sam3ImageSegmentResult, ()),
    "sam3_1/image.segment": (Sam31ImageSegmentResult, ()),
    "sam3_1/video.segment": (Sam31VideoSegmentResult, (("frames", Sam31VideoSegmentVideoFramesResult), ("images", Sam31VideoSegmentFramesResult), ("image", Sam31VideoSegmentFrameResult),)),
    "seedvr2/video.upscale": (Seedvr2VideoUpscaleResult, (("frames", Seedvr2VideoUpscaleVideoFramesResult), ("images", Seedvr2VideoUpscaleFramesResult), ("image", Seedvr2VideoUpscaleFrameResult), ("audio", Seedvr2VideoUpscaleAudioResult),)),
    "sidon/audio.enhance": (SidonAudioEnhanceResult, ()),
    "siglip2/image.embed": (Siglip2ImageEmbedResult, ()),
    "siglip2/text.embed": (Siglip2TextEmbedResult, ()),
    "stable_audio/audio.generate": (StableAudioAudioGenerateResult, ()),
    "transnet2/video.shots": (Transnet2VideoShotsResult, ()),
    "video_depth_anything/video.geometry": (VideoDepthAnythingVideoGeometryResult, (("frames", VideoDepthAnythingVideoGeometryVideoFramesResult), ("images", VideoDepthAnythingVideoGeometryFramesResult), ("image", VideoDepthAnythingVideoGeometryFrameResult), ("raster", VideoDepthAnythingVideoGeometryRasterResult),)),
    "video_depth_anything:metric/video.geometry": (VideoDepthAnythingMetricVideoGeometryResult, (("frames", VideoDepthAnythingMetricVideoGeometryVideoFramesResult), ("images", VideoDepthAnythingMetricVideoGeometryFramesResult), ("image", VideoDepthAnythingMetricVideoGeometryFrameResult), ("raster", VideoDepthAnythingMetricVideoGeometryRasterResult),)),
    "videomae/video.classify": (VideomaeVideoClassifyResult, ()),
    "videoprism/text.embed": (VideoprismTextEmbedResult, ()),
    "videoprism/video.embed": (VideoprismVideoEmbedResult, ()),
    "vitmatte/image.matte": (VitmatteImageMatteResult, ()),
    "voice_isolator/audio.enhance": (VoiceIsolatorAudioEnhanceResult, ()),
    "voxcpm2/audio.speech": (Voxcpm2AudioSpeechResult, ()),
    "yue2/audio.generate": (Yue2AudioGenerateResult, ()),
    "yunet/image.detect_face": (YunetImageDetectFaceResult, ()),
    "z_image/image.generate": (ZImageImageGenerateResult, ()),
    "zonos2/audio.speech": (Zonos2AudioSpeechResult, ()),
    "zonos3/audio.speech": (Zonos3AudioSpeechResult, ()),
}
"""The result class of each kind, and the `formats` key and the result class of each other `formats`."""


class SyncKinds:
    @overload
    def run(self, kind: Literal["ace_step/audio.generate"], *, inputs: AceStepAudioGenerateInputs, params: AceStepAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: AceStepAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> AceStepAudioGenerateResult: ...

    @overload
    def run(self, kind: Literal["anima/image.generate"], *, inputs: AnimaImageGenerateInputs, params: AnimaImageGenerateParams | None = None, formats: ImageFormats | None = None, components: AnimaImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> AnimaImageGenerateResult: ...

    @overload
    def run(self, kind: Literal["anyline/image.lineart"], *, inputs: AnylineImageLineartInputs, params: AnylineImageLineartParams | None = None, formats: ImageFormats | None = None, components: AnylineImageLineartComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> AnylineImageLineartResult: ...

    @overload
    def run(self, kind: Literal["beat_this/audio.beats"], *, inputs: BeatThisAudioBeatsInputs, params: BeatThisAudioBeatsParams | None = None, formats: BeatsFormats | None = None, components: BeatThisAudioBeatsComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> BeatThisAudioBeatsResult: ...

    @overload
    def run(self, kind: Literal["ben2/image.matte"], *, inputs: Ben2ImageMatteInputs, params: Ben2ImageMatteParams | None = None, formats: ImageFormats | None = None, components: Ben2ImageMatteComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ben2ImageMatteResult: ...

    @overload
    def run(self, kind: Literal["birefnet/image.matte"], *, inputs: BirefnetImageMatteInputs, params: BirefnetImageMatteParams | None = None, formats: ImageFormats | None = None, components: BirefnetImageMatteComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> BirefnetImageMatteResult: ...

    @overload
    def run(self, kind: Literal["birefnet:matting/image.matte"], *, inputs: BirefnetMattingImageMatteInputs, params: BirefnetMattingImageMatteParams | None = None, formats: ImageFormats | None = None, components: BirefnetMattingImageMatteComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> BirefnetMattingImageMatteResult: ...

    @overload
    def run(self, kind: Literal["bs_roformer/audio.separate"], *, inputs: BsRoformerAudioSeparateInputs, params: BsRoformerAudioSeparateParams | None = None, formats: AudioFormats | None = None, components: BsRoformerAudioSeparateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> BsRoformerAudioSeparateResult: ...

    @overload
    def run(self, kind: Literal["cohere_asr2/audio.transcribe"], *, inputs: CohereAsr2AudioTranscribeInputs, params: CohereAsr2AudioTranscribeParams | None = None, formats: TranscriptFormats | None = None, components: CohereAsr2AudioTranscribeComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> CohereAsr2AudioTranscribeResult: ...

    @overload
    def run(self, kind: Literal["cotracker3/video.track_points"], *, inputs: Cotracker3VideoTrackPointsInputs, params: Cotracker3VideoTrackPointsParams | None = None, formats: TrajectoriesFormats | None = None, components: Cotracker3VideoTrackPointsComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Cotracker3VideoTrackPointsResult: ...

    @overload
    def run(self, kind: Literal["ddcolor/image.colorize"], *, inputs: DdcolorImageColorizeInputs, params: DdcolorImageColorizeParams | None = None, formats: ImageFormats | None = None, components: DdcolorImageColorizeComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> DdcolorImageColorizeResult: ...

    @overload
    def run(self, kind: Literal["depth_anything3/image.geometry"], *, inputs: DepthAnything3ImageGeometryInputs, params: DepthAnything3ImageGeometryParams | None = None, formats: RasterFormats | None = None, components: DepthAnything3ImageGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> DepthAnything3ImageGeometryResult: ...

    @overload
    def run(self, kind: Literal["depth_anything3:video/video.reconstruct"], *, inputs: DepthAnything3VideoVideoReconstructInputs, params: DepthAnything3VideoVideoReconstructParams | None = None, formats: RasterFormats | None = None, components: DepthAnything3VideoVideoReconstructComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> DepthAnything3VideoVideoReconstructResult: ...

    @overload
    def run(self, kind: Literal["dinov2/image.embed"], *, inputs: Dinov2ImageEmbedInputs, params: Dinov2ImageEmbedParams | None = None, formats: EmbeddingFormats | None = None, components: Dinov2ImageEmbedComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Dinov2ImageEmbedResult: ...

    @overload
    def run(self, kind: Literal["dwpose/image.pose"], *, inputs: DwposeImagePoseInputs, params: DwposeImagePoseParams | None = None, formats: PosesFormats | None = None, components: DwposeImagePoseComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> DwposeImagePoseResult: ...

    @overload
    def run(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoAndFramesFormats, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> FgtVideoInpaintVideoFramesResult: ...

    @overload
    def run(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoFramesFormats, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> FgtVideoInpaintFramesResult: ...

    @overload
    def run(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoFrameFormats, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> FgtVideoInpaintFrameResult: ...

    @overload
    def run(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoAudioFormats, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> FgtVideoInpaintAudioResult: ...

    @overload
    def run(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoFormats | None = None, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> FgtVideoInpaintResult: ...

    @overload
    def run(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> FgtVideoInpaintResult | FgtVideoInpaintVideoFramesResult | FgtVideoInpaintFramesResult | FgtVideoInpaintFrameResult | FgtVideoInpaintAudioResult: ...

    @overload
    def run(self, kind: Literal["fibo2/image.edit"], *, inputs: Fibo2ImageEditInputs, params: Fibo2ImageEditParams | None = None, formats: ImageFormats | None = None, components: Fibo2ImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Fibo2ImageEditResult: ...

    @overload
    def run(self, kind: Literal["fibo2/image.generate"], *, inputs: Fibo2ImageGenerateInputs, params: Fibo2ImageGenerateParams | None = None, formats: ImageFormats | None = None, components: Fibo2ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Fibo2ImageGenerateResult: ...

    @overload
    def run(self, kind: Literal["fish_drama3/audio.speech"], *, inputs: FishDrama3AudioSpeechInputs, params: FishDrama3AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: FishDrama3AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> FishDrama3AudioSpeechResult: ...

    @overload
    def run(self, kind: Literal["flux3/image.edit"], *, inputs: Flux3ImageEditInputs, params: Flux3ImageEditParams | None = None, formats: ImageFormats | None = None, components: Flux3ImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Flux3ImageEditResult: ...

    @overload
    def run(self, kind: Literal["flux3/image.generate"], *, inputs: Flux3ImageGenerateInputs, params: Flux3ImageGenerateParams | None = None, formats: ImageFormats | None = None, components: Flux3ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Flux3ImageGenerateResult: ...

    @overload
    def run(self, kind: Literal["git/image.caption"], *, inputs: GitImageCaptionInputs, params: GitImageCaptionParams | None = None, formats: CaptionFormats | None = None, components: GitImageCaptionComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> GitImageCaptionResult: ...

    @overload
    def run(self, kind: Literal["git:vatex/video.caption"], *, inputs: GitVatexVideoCaptionInputs, params: GitVatexVideoCaptionParams | None = None, formats: CaptionFormats | None = None, components: GitVatexVideoCaptionComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> GitVatexVideoCaptionResult: ...

    @overload
    def run(self, kind: Literal["htdemucs/audio.separate"], *, inputs: HtdemucsAudioSeparateInputs, params: HtdemucsAudioSeparateParams | None = None, formats: AudioFormats | None = None, components: HtdemucsAudioSeparateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> HtdemucsAudioSeparateResult: ...

    @overload
    def run(self, kind: Literal["ideogram4/image.generate"], *, inputs: Ideogram4ImageGenerateInputs, params: Ideogram4ImageGenerateParams | None = None, formats: ImageFormats | None = None, components: Ideogram4ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ideogram4ImageGenerateResult: ...

    @overload
    def run(self, kind: Literal["irodori_tts/audio.speech"], *, inputs: IrodoriTtsAudioSpeechInputs, params: IrodoriTtsAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: IrodoriTtsAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> IrodoriTtsAudioSpeechResult: ...

    @overload
    def run(self, kind: Literal["kandinsky_imagesr/image.upscale"], *, inputs: KandinskyImagesrImageUpscaleInputs, params: KandinskyImagesrImageUpscaleParams | None = None, formats: ImageFormats | None = None, components: KandinskyImagesrImageUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> KandinskyImagesrImageUpscaleResult: ...

    @overload
    def run(self, kind: Literal["krea2/image.generate"], *, inputs: Krea2ImageGenerateInputs, params: Krea2ImageGenerateParams | None = None, formats: ImageFormats | None = None, components: Krea2ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Krea2ImageGenerateResult: ...

    @overload
    def run(self, kind: Literal["lama/image.inpaint"], *, inputs: LamaImageInpaintInputs, params: LamaImageInpaintParams | None = None, formats: ImageFormats | None = None, components: LamaImageInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> LamaImageInpaintResult: ...

    @overload
    def run(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateVideoFramesResult: ...

    @overload
    def run(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFramesFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateFramesResult: ...

    @overload
    def run(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFrameFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateFrameResult: ...

    @overload
    def run(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoAudioFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateAudioResult: ...

    @overload
    def run(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFormats | None = None, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateResult: ...

    @overload
    def run(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateResult | Ltx2VideoGenerateVideoFramesResult | Ltx2VideoGenerateFramesResult | Ltx2VideoGenerateFrameResult | Ltx2VideoGenerateAudioResult: ...

    @overload
    def run(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2BaseVideoGenerateVideoFramesResult: ...

    @overload
    def run(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoFramesFormats, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2BaseVideoGenerateFramesResult: ...

    @overload
    def run(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoFrameFormats, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2BaseVideoGenerateFrameResult: ...

    @overload
    def run(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoAudioFormats, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2BaseVideoGenerateAudioResult: ...

    @overload
    def run(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2BaseVideoGenerateResult: ...

    @overload
    def run(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2BaseVideoGenerateResult | Ltx2BaseVideoGenerateVideoFramesResult | Ltx2BaseVideoGenerateFramesResult | Ltx2BaseVideoGenerateFrameResult | Ltx2BaseVideoGenerateAudioResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3VideoGenerateVideoFramesResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoFramesFormats, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3VideoGenerateFramesResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3VideoGenerateFrameResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoAudioFormats, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3VideoGenerateAudioResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3VideoGenerateResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3VideoGenerateResult | MinimaxH3VideoGenerateVideoFramesResult | MinimaxH3VideoGenerateFramesResult | MinimaxH3VideoGenerateFrameResult | MinimaxH3VideoGenerateAudioResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3BaseVideoGenerateVideoFramesResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoFramesFormats, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3BaseVideoGenerateFramesResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3BaseVideoGenerateFrameResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoAudioFormats, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3BaseVideoGenerateAudioResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3BaseVideoGenerateResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3BaseVideoGenerateResult | MinimaxH3BaseVideoGenerateVideoFramesResult | MinimaxH3BaseVideoGenerateFramesResult | MinimaxH3BaseVideoGenerateFrameResult | MinimaxH3BaseVideoGenerateAudioResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateVideoFramesResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFramesFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateFramesResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateFrameResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoAudioFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateAudioResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateResult | MinimaxH3Ref2vaVideoGenerateVideoFramesResult | MinimaxH3Ref2vaVideoGenerateFramesResult | MinimaxH3Ref2vaVideoGenerateFrameResult | MinimaxH3Ref2vaVideoGenerateAudioResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaBaseVideoGenerateVideoFramesResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoFramesFormats, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaBaseVideoGenerateFramesResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaBaseVideoGenerateFrameResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoAudioFormats, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaBaseVideoGenerateAudioResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaBaseVideoGenerateResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaBaseVideoGenerateResult | MinimaxH3Ref2vaBaseVideoGenerateVideoFramesResult | MinimaxH3Ref2vaBaseVideoGenerateFramesResult | MinimaxH3Ref2vaBaseVideoGenerateFrameResult | MinimaxH3Ref2vaBaseVideoGenerateAudioResult: ...

    @overload
    def run(self, kind: Literal["minimax_h3_image/image.edit"], *, inputs: MinimaxH3ImageImageEditInputs, params: MinimaxH3ImageImageEditParams | None = None, formats: ImageFormats | None = None, components: MinimaxH3ImageImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3ImageImageEditResult: ...

    @overload
    def run(self, kind: Literal["minimax_music3/audio.generate"], *, inputs: MinimaxMusic3AudioGenerateInputs, params: MinimaxMusic3AudioGenerateParams | None = None, formats: AudioFormats | None = None, components: MinimaxMusic3AudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxMusic3AudioGenerateResult: ...

    @overload
    def run(self, kind: Literal["moge2/image.geometry"], *, inputs: Moge2ImageGeometryInputs, params: Moge2ImageGeometryParams | None = None, formats: RasterFormats | None = None, components: Moge2ImageGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Moge2ImageGeometryResult: ...

    @overload
    def run(self, kind: Literal["moge3/image.geometry"], *, inputs: Moge3ImageGeometryInputs, params: Moge3ImageGeometryParams | None = None, formats: RasterFormats | None = None, components: Moge3ImageGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Moge3ImageGeometryResult: ...

    @overload
    def run(self, kind: Literal["moss_image/image.generate"], *, inputs: MossImageImageGenerateInputs, params: MossImageImageGenerateParams | None = None, formats: ImageFormats | None = None, components: MossImageImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MossImageImageGenerateResult: ...

    @overload
    def run(self, kind: Literal["moss_soundeffect/audio.generate"], *, inputs: MossSoundeffectAudioGenerateInputs, params: MossSoundeffectAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: MossSoundeffectAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MossSoundeffectAudioGenerateResult: ...

    @overload
    def run(self, kind: Literal["moss_transcribe_diarize/audio.transcribe"], *, inputs: MossTranscribeDiarizeAudioTranscribeInputs, params: MossTranscribeDiarizeAudioTranscribeParams | None = None, formats: TranscriptFormats | None = None, components: MossTranscribeDiarizeAudioTranscribeComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MossTranscribeDiarizeAudioTranscribeResult: ...

    @overload
    def run(self, kind: Literal["nafnet/image.enhance"], *, inputs: NafnetImageEnhanceInputs, params: NafnetImageEnhanceParams | None = None, formats: ImageFormats | None = None, components: NafnetImageEnhanceComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> NafnetImageEnhanceResult: ...

    @overload
    def run(self, kind: Literal["nafnet:deblur/image.enhance"], *, inputs: NafnetDeblurImageEnhanceInputs, params: NafnetDeblurImageEnhanceParams | None = None, formats: ImageFormats | None = None, components: NafnetDeblurImageEnhanceComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> NafnetDeblurImageEnhanceResult: ...

    @overload
    def run(self, kind: Literal["qwen3_asr/audio.transcribe"], *, inputs: Qwen3AsrAudioTranscribeInputs, params: Qwen3AsrAudioTranscribeParams | None = None, formats: TranscriptFormats | None = None, components: Qwen3AsrAudioTranscribeComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Qwen3AsrAudioTranscribeResult: ...

    @overload
    def run(self, kind: Literal["qwen3_tts/audio.speech"], *, inputs: Qwen3TtsAudioSpeechInputs, params: Qwen3TtsAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Qwen3TtsAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Qwen3TtsAudioSpeechResult: ...

    @overload
    def run(self, kind: Literal["qwen3_tts:voicedesign/audio.speech"], *, inputs: Qwen3TtsVoicedesignAudioSpeechInputs, params: Qwen3TtsVoicedesignAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Qwen3TtsVoicedesignAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Qwen3TtsVoicedesignAudioSpeechResult: ...

    @overload
    def run(self, kind: Literal["qwen_image2_1/image.edit"], *, inputs: QwenImage21ImageEditInputs, params: QwenImage21ImageEditParams | None = None, formats: ImageFormats | None = None, components: QwenImage21ImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> QwenImage21ImageEditResult: ...

    @overload
    def run(self, kind: Literal["qwen_image2_1/image.generate"], *, inputs: QwenImage21ImageGenerateInputs, params: QwenImage21ImageGenerateParams | None = None, formats: ImageFormats | None = None, components: QwenImage21ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> QwenImage21ImageGenerateResult: ...

    @overload
    def run(self, kind: Literal["real_cugan/image.upscale"], *, inputs: RealCuganImageUpscaleInputs, params: RealCuganImageUpscaleParams | None = None, formats: ImageFormats | None = None, components: RealCuganImageUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RealCuganImageUpscaleResult: ...

    @overload
    def run(self, kind: Literal["realesrgan/image.upscale"], *, inputs: RealesrganImageUpscaleInputs, params: RealesrganImageUpscaleParams | None = None, formats: ImageFormats | None = None, components: RealesrganImageUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RealesrganImageUpscaleResult: ...

    @overload
    def run(self, kind: Literal["realesrgan:animevideov3/image.upscale"], *, inputs: RealesrganAnimevideov3ImageUpscaleInputs, params: RealesrganAnimevideov3ImageUpscaleParams | None = None, formats: ImageFormats | None = None, components: RealesrganAnimevideov3ImageUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RealesrganAnimevideov3ImageUpscaleResult: ...

    @overload
    def run(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoAndFramesFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleVideoFramesResult: ...

    @overload
    def run(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFramesFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleFramesResult: ...

    @overload
    def run(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFrameFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleFrameResult: ...

    @overload
    def run(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoAudioFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleAudioResult: ...

    @overload
    def run(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFormats | None = None, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleResult: ...

    @overload
    def run(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleResult | RelayVsrVideoUpscaleVideoFramesResult | RelayVsrVideoUpscaleFramesResult | RelayVsrVideoUpscaleFrameResult | RelayVsrVideoUpscaleAudioResult: ...

    @overload
    def run(self, kind: Literal["rf_detr/image.detect"], *, inputs: RfDetrImageDetectInputs, params: RfDetrImageDetectParams | None = None, formats: DetectionsFormats | None = None, components: RfDetrImageDetectComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RfDetrImageDetectResult: ...

    @overload
    def run(self, kind: Literal["rf_detr/video.track"], *, inputs: RfDetrVideoTrackInputs, params: RfDetrVideoTrackParams | None = None, formats: TracksFormats | None = None, components: RfDetrVideoTrackComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RfDetrVideoTrackResult: ...

    @overload
    def run(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoAndFramesFormats, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RifeVideoInterpolateVideoFramesResult: ...

    @overload
    def run(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoFramesFormats, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RifeVideoInterpolateFramesResult: ...

    @overload
    def run(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoFrameFormats, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RifeVideoInterpolateFrameResult: ...

    @overload
    def run(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoAudioFormats, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RifeVideoInterpolateAudioResult: ...

    @overload
    def run(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoFormats | None = None, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RifeVideoInterpolateResult: ...

    @overload
    def run(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RifeVideoInterpolateResult | RifeVideoInterpolateVideoFramesResult | RifeVideoInterpolateFramesResult | RifeVideoInterpolateFrameResult | RifeVideoInterpolateAudioResult: ...

    @overload
    def run(self, kind: Literal["rtmw/image.pose"], *, inputs: RtmwImagePoseInputs, params: RtmwImagePoseParams | None = None, formats: PosesFormats | None = None, components: RtmwImagePoseComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RtmwImagePoseResult: ...

    @overload
    def run(self, kind: Literal["sam/image.segment"], *, inputs: SamImageSegmentInputs, params: SamImageSegmentParams | None = None, formats: ImageFormats | None = None, components: SamImageSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> SamImageSegmentResult: ...

    @overload
    def run(self, kind: Literal["sam2_1/image.segment"], *, inputs: Sam21ImageSegmentInputs, params: Sam21ImageSegmentParams | None = None, formats: ImageFormats | None = None, components: Sam21ImageSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam21ImageSegmentResult: ...

    @overload
    def run(self, kind: Literal["sam2_1/video.segment"], *, inputs: Sam21VideoSegmentInputs, params: Sam21VideoSegmentParams | None = None, formats: VideoAndFramesFormats, components: Sam21VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam21VideoSegmentVideoFramesResult: ...

    @overload
    def run(self, kind: Literal["sam2_1/video.segment"], *, inputs: Sam21VideoSegmentInputs, params: Sam21VideoSegmentParams | None = None, formats: VideoFramesFormats, components: Sam21VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam21VideoSegmentFramesResult: ...

    @overload
    def run(self, kind: Literal["sam2_1/video.segment"], *, inputs: Sam21VideoSegmentInputs, params: Sam21VideoSegmentParams | None = None, formats: VideoFrameFormats, components: Sam21VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam21VideoSegmentFrameResult: ...

    @overload
    def run(self, kind: Literal["sam2_1/video.segment"], *, inputs: Sam21VideoSegmentInputs, params: Sam21VideoSegmentParams | None = None, formats: VideoFormats | None = None, components: Sam21VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam21VideoSegmentResult: ...

    @overload
    def run(self, kind: Literal["sam2_1/video.segment"], *, inputs: Sam21VideoSegmentInputs, params: Sam21VideoSegmentParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats, components: Sam21VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam21VideoSegmentResult | Sam21VideoSegmentVideoFramesResult | Sam21VideoSegmentFramesResult | Sam21VideoSegmentFrameResult: ...

    @overload
    def run(self, kind: Literal["sam3/image.segment"], *, inputs: Sam3ImageSegmentInputs, params: Sam3ImageSegmentParams | None = None, formats: DetectionsFormats | None = None, components: Sam3ImageSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam3ImageSegmentResult: ...

    @overload
    def run(self, kind: Literal["sam3_1/image.segment"], *, inputs: Sam31ImageSegmentInputs, params: Sam31ImageSegmentParams | None = None, formats: DetectionsFormats | None = None, components: Sam31ImageSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam31ImageSegmentResult: ...

    @overload
    def run(self, kind: Literal["sam3_1/video.segment"], *, inputs: Sam31VideoSegmentInputs, params: Sam31VideoSegmentParams | None = None, formats: VideoAndFramesFormats, components: Sam31VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam31VideoSegmentVideoFramesResult: ...

    @overload
    def run(self, kind: Literal["sam3_1/video.segment"], *, inputs: Sam31VideoSegmentInputs, params: Sam31VideoSegmentParams | None = None, formats: VideoFramesFormats, components: Sam31VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam31VideoSegmentFramesResult: ...

    @overload
    def run(self, kind: Literal["sam3_1/video.segment"], *, inputs: Sam31VideoSegmentInputs, params: Sam31VideoSegmentParams | None = None, formats: VideoFrameFormats, components: Sam31VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam31VideoSegmentFrameResult: ...

    @overload
    def run(self, kind: Literal["sam3_1/video.segment"], *, inputs: Sam31VideoSegmentInputs, params: Sam31VideoSegmentParams | None = None, formats: VideoFormats | None = None, components: Sam31VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam31VideoSegmentResult: ...

    @overload
    def run(self, kind: Literal["sam3_1/video.segment"], *, inputs: Sam31VideoSegmentInputs, params: Sam31VideoSegmentParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats, components: Sam31VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam31VideoSegmentResult | Sam31VideoSegmentVideoFramesResult | Sam31VideoSegmentFramesResult | Sam31VideoSegmentFrameResult: ...

    @overload
    def run(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoAndFramesFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleVideoFramesResult: ...

    @overload
    def run(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFramesFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleFramesResult: ...

    @overload
    def run(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFrameFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleFrameResult: ...

    @overload
    def run(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoAudioFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleAudioResult: ...

    @overload
    def run(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFormats | None = None, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleResult: ...

    @overload
    def run(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleResult | Seedvr2VideoUpscaleVideoFramesResult | Seedvr2VideoUpscaleFramesResult | Seedvr2VideoUpscaleFrameResult | Seedvr2VideoUpscaleAudioResult: ...

    @overload
    def run(self, kind: Literal["sidon/audio.enhance"], *, inputs: SidonAudioEnhanceInputs, params: SidonAudioEnhanceParams | None = None, formats: AudioFormats | None = None, components: SidonAudioEnhanceComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> SidonAudioEnhanceResult: ...

    @overload
    def run(self, kind: Literal["siglip2/image.embed"], *, inputs: Siglip2ImageEmbedInputs, params: Siglip2ImageEmbedParams | None = None, formats: EmbeddingFormats | None = None, components: Siglip2ImageEmbedComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Siglip2ImageEmbedResult: ...

    @overload
    def run(self, kind: Literal["siglip2/text.embed"], *, inputs: Siglip2TextEmbedInputs, params: Siglip2TextEmbedParams | None = None, formats: EmbeddingFormats | None = None, components: Siglip2TextEmbedComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Siglip2TextEmbedResult: ...

    @overload
    def run(self, kind: Literal["stable_audio/audio.generate"], *, inputs: StableAudioAudioGenerateInputs, params: StableAudioAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: StableAudioAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> StableAudioAudioGenerateResult: ...

    @overload
    def run(self, kind: Literal["transnet2/video.shots"], *, inputs: Transnet2VideoShotsInputs, params: Transnet2VideoShotsParams | None = None, formats: ShotsFormats | None = None, components: Transnet2VideoShotsComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Transnet2VideoShotsResult: ...

    @overload
    def run(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoAndFramesFormats, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingVideoGeometryVideoFramesResult: ...

    @overload
    def run(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoFramesFormats, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingVideoGeometryFramesResult: ...

    @overload
    def run(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoFrameFormats, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingVideoGeometryFrameResult: ...

    @overload
    def run(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoRasterFormats, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingVideoGeometryRasterResult: ...

    @overload
    def run(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoFormats | None = None, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingVideoGeometryResult: ...

    @overload
    def run(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoRasterFormats, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingVideoGeometryResult | VideoDepthAnythingVideoGeometryVideoFramesResult | VideoDepthAnythingVideoGeometryFramesResult | VideoDepthAnythingVideoGeometryFrameResult | VideoDepthAnythingVideoGeometryRasterResult: ...

    @overload
    def run(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoAndFramesFormats, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingMetricVideoGeometryVideoFramesResult: ...

    @overload
    def run(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoFramesFormats, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingMetricVideoGeometryFramesResult: ...

    @overload
    def run(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoFrameFormats, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingMetricVideoGeometryFrameResult: ...

    @overload
    def run(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoRasterFormats, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingMetricVideoGeometryRasterResult: ...

    @overload
    def run(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoFormats | None = None, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingMetricVideoGeometryResult: ...

    @overload
    def run(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoRasterFormats, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingMetricVideoGeometryResult | VideoDepthAnythingMetricVideoGeometryVideoFramesResult | VideoDepthAnythingMetricVideoGeometryFramesResult | VideoDepthAnythingMetricVideoGeometryFrameResult | VideoDepthAnythingMetricVideoGeometryRasterResult: ...

    @overload
    def run(self, kind: Literal["videomae/video.classify"], *, inputs: VideomaeVideoClassifyInputs, params: VideomaeVideoClassifyParams | None = None, formats: ClassesFormats | None = None, components: VideomaeVideoClassifyComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideomaeVideoClassifyResult: ...

    @overload
    def run(self, kind: Literal["videoprism/text.embed"], *, inputs: VideoprismTextEmbedInputs, params: VideoprismTextEmbedParams | None = None, formats: EmbeddingFormats | None = None, components: VideoprismTextEmbedComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoprismTextEmbedResult: ...

    @overload
    def run(self, kind: Literal["videoprism/video.embed"], *, inputs: VideoprismVideoEmbedInputs, params: VideoprismVideoEmbedParams | None = None, formats: EmbeddingFormats | None = None, components: VideoprismVideoEmbedComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoprismVideoEmbedResult: ...

    @overload
    def run(self, kind: Literal["vitmatte/image.matte"], *, inputs: VitmatteImageMatteInputs, params: VitmatteImageMatteParams | None = None, formats: ImageFormats | None = None, components: VitmatteImageMatteComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VitmatteImageMatteResult: ...

    @overload
    def run(self, kind: Literal["voice_isolator/audio.enhance"], *, inputs: VoiceIsolatorAudioEnhanceInputs, params: VoiceIsolatorAudioEnhanceParams | None = None, formats: AudioFormats | None = None, components: VoiceIsolatorAudioEnhanceComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VoiceIsolatorAudioEnhanceResult: ...

    @overload
    def run(self, kind: Literal["voxcpm2/audio.speech"], *, inputs: Voxcpm2AudioSpeechInputs, params: Voxcpm2AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Voxcpm2AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Voxcpm2AudioSpeechResult: ...

    @overload
    def run(self, kind: Literal["yue2/audio.generate"], *, inputs: Yue2AudioGenerateInputs, params: Yue2AudioGenerateParams | None = None, formats: AudioFormats | None = None, components: Yue2AudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Yue2AudioGenerateResult: ...

    @overload
    def run(self, kind: Literal["yunet/image.detect_face"], *, inputs: YunetImageDetectFaceInputs, params: YunetImageDetectFaceParams | None = None, formats: FacesFormats | None = None, components: YunetImageDetectFaceComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> YunetImageDetectFaceResult: ...

    @overload
    def run(self, kind: Literal["z_image/image.generate"], *, inputs: ZImageImageGenerateInputs, params: ZImageImageGenerateParams | None = None, formats: ImageFormats | None = None, components: ZImageImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> ZImageImageGenerateResult: ...

    @overload
    def run(self, kind: Literal["zonos2/audio.speech"], *, inputs: Zonos2AudioSpeechInputs, params: Zonos2AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Zonos2AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Zonos2AudioSpeechResult: ...

    @overload
    def run(self, kind: Literal["zonos3/audio.speech"], *, inputs: Zonos3AudioSpeechInputs, params: Zonos3AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Zonos3AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Zonos3AudioSpeechResult: ...

    def run(self, kind: str, *, inputs: Mapping[str, Any], params: Mapping[str, Any] | None = None, formats: Mapping[str, Any] | None = None, components: Mapping[str, Any] | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Any:
        """Runs a job and waits for it. `inputs`, `params`, `formats` and `components` take the keys of
        the request JSON; a media input is a file path. `on_progress` receives each `Progress` and
        `on_log` each `LogRecord`, on the thread that reads the session. `id` is the job ID, a random
        UUID by default. An interrupt while waiting cancels the job."""
        return self._run_kind(kind, inputs=inputs, params=params, formats=formats, components=components, id=id, on_progress=on_progress, on_log=on_log)

    @overload
    def submit(self, kind: Literal["ace_step/audio.generate"], *, inputs: AceStepAudioGenerateInputs, params: AceStepAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: AceStepAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[AceStepAudioGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["anima/image.generate"], *, inputs: AnimaImageGenerateInputs, params: AnimaImageGenerateParams | None = None, formats: ImageFormats | None = None, components: AnimaImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[AnimaImageGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["anyline/image.lineart"], *, inputs: AnylineImageLineartInputs, params: AnylineImageLineartParams | None = None, formats: ImageFormats | None = None, components: AnylineImageLineartComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[AnylineImageLineartResult]: ...

    @overload
    def submit(self, kind: Literal["beat_this/audio.beats"], *, inputs: BeatThisAudioBeatsInputs, params: BeatThisAudioBeatsParams | None = None, formats: BeatsFormats | None = None, components: BeatThisAudioBeatsComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[BeatThisAudioBeatsResult]: ...

    @overload
    def submit(self, kind: Literal["ben2/image.matte"], *, inputs: Ben2ImageMatteInputs, params: Ben2ImageMatteParams | None = None, formats: ImageFormats | None = None, components: Ben2ImageMatteComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ben2ImageMatteResult]: ...

    @overload
    def submit(self, kind: Literal["birefnet/image.matte"], *, inputs: BirefnetImageMatteInputs, params: BirefnetImageMatteParams | None = None, formats: ImageFormats | None = None, components: BirefnetImageMatteComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[BirefnetImageMatteResult]: ...

    @overload
    def submit(self, kind: Literal["birefnet:matting/image.matte"], *, inputs: BirefnetMattingImageMatteInputs, params: BirefnetMattingImageMatteParams | None = None, formats: ImageFormats | None = None, components: BirefnetMattingImageMatteComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[BirefnetMattingImageMatteResult]: ...

    @overload
    def submit(self, kind: Literal["bs_roformer/audio.separate"], *, inputs: BsRoformerAudioSeparateInputs, params: BsRoformerAudioSeparateParams | None = None, formats: AudioFormats | None = None, components: BsRoformerAudioSeparateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[BsRoformerAudioSeparateResult]: ...

    @overload
    def submit(self, kind: Literal["cohere_asr2/audio.transcribe"], *, inputs: CohereAsr2AudioTranscribeInputs, params: CohereAsr2AudioTranscribeParams | None = None, formats: TranscriptFormats | None = None, components: CohereAsr2AudioTranscribeComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[CohereAsr2AudioTranscribeResult]: ...

    @overload
    def submit(self, kind: Literal["cotracker3/video.track_points"], *, inputs: Cotracker3VideoTrackPointsInputs, params: Cotracker3VideoTrackPointsParams | None = None, formats: TrajectoriesFormats | None = None, components: Cotracker3VideoTrackPointsComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Cotracker3VideoTrackPointsResult]: ...

    @overload
    def submit(self, kind: Literal["ddcolor/image.colorize"], *, inputs: DdcolorImageColorizeInputs, params: DdcolorImageColorizeParams | None = None, formats: ImageFormats | None = None, components: DdcolorImageColorizeComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[DdcolorImageColorizeResult]: ...

    @overload
    def submit(self, kind: Literal["depth_anything3/image.geometry"], *, inputs: DepthAnything3ImageGeometryInputs, params: DepthAnything3ImageGeometryParams | None = None, formats: RasterFormats | None = None, components: DepthAnything3ImageGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[DepthAnything3ImageGeometryResult]: ...

    @overload
    def submit(self, kind: Literal["depth_anything3:video/video.reconstruct"], *, inputs: DepthAnything3VideoVideoReconstructInputs, params: DepthAnything3VideoVideoReconstructParams | None = None, formats: RasterFormats | None = None, components: DepthAnything3VideoVideoReconstructComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[DepthAnything3VideoVideoReconstructResult]: ...

    @overload
    def submit(self, kind: Literal["dinov2/image.embed"], *, inputs: Dinov2ImageEmbedInputs, params: Dinov2ImageEmbedParams | None = None, formats: EmbeddingFormats | None = None, components: Dinov2ImageEmbedComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Dinov2ImageEmbedResult]: ...

    @overload
    def submit(self, kind: Literal["dwpose/image.pose"], *, inputs: DwposeImagePoseInputs, params: DwposeImagePoseParams | None = None, formats: PosesFormats | None = None, components: DwposeImagePoseComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[DwposeImagePoseResult]: ...

    @overload
    def submit(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoAndFramesFormats, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[FgtVideoInpaintVideoFramesResult]: ...

    @overload
    def submit(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoFramesFormats, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[FgtVideoInpaintFramesResult]: ...

    @overload
    def submit(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoFrameFormats, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[FgtVideoInpaintFrameResult]: ...

    @overload
    def submit(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoAudioFormats, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[FgtVideoInpaintAudioResult]: ...

    @overload
    def submit(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoFormats | None = None, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[FgtVideoInpaintResult]: ...

    @overload
    def submit(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[FgtVideoInpaintResult | FgtVideoInpaintVideoFramesResult | FgtVideoInpaintFramesResult | FgtVideoInpaintFrameResult | FgtVideoInpaintAudioResult]: ...

    @overload
    def submit(self, kind: Literal["fibo2/image.edit"], *, inputs: Fibo2ImageEditInputs, params: Fibo2ImageEditParams | None = None, formats: ImageFormats | None = None, components: Fibo2ImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Fibo2ImageEditResult]: ...

    @overload
    def submit(self, kind: Literal["fibo2/image.generate"], *, inputs: Fibo2ImageGenerateInputs, params: Fibo2ImageGenerateParams | None = None, formats: ImageFormats | None = None, components: Fibo2ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Fibo2ImageGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["fish_drama3/audio.speech"], *, inputs: FishDrama3AudioSpeechInputs, params: FishDrama3AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: FishDrama3AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[FishDrama3AudioSpeechResult]: ...

    @overload
    def submit(self, kind: Literal["flux3/image.edit"], *, inputs: Flux3ImageEditInputs, params: Flux3ImageEditParams | None = None, formats: ImageFormats | None = None, components: Flux3ImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Flux3ImageEditResult]: ...

    @overload
    def submit(self, kind: Literal["flux3/image.generate"], *, inputs: Flux3ImageGenerateInputs, params: Flux3ImageGenerateParams | None = None, formats: ImageFormats | None = None, components: Flux3ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Flux3ImageGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["git/image.caption"], *, inputs: GitImageCaptionInputs, params: GitImageCaptionParams | None = None, formats: CaptionFormats | None = None, components: GitImageCaptionComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[GitImageCaptionResult]: ...

    @overload
    def submit(self, kind: Literal["git:vatex/video.caption"], *, inputs: GitVatexVideoCaptionInputs, params: GitVatexVideoCaptionParams | None = None, formats: CaptionFormats | None = None, components: GitVatexVideoCaptionComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[GitVatexVideoCaptionResult]: ...

    @overload
    def submit(self, kind: Literal["htdemucs/audio.separate"], *, inputs: HtdemucsAudioSeparateInputs, params: HtdemucsAudioSeparateParams | None = None, formats: AudioFormats | None = None, components: HtdemucsAudioSeparateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[HtdemucsAudioSeparateResult]: ...

    @overload
    def submit(self, kind: Literal["ideogram4/image.generate"], *, inputs: Ideogram4ImageGenerateInputs, params: Ideogram4ImageGenerateParams | None = None, formats: ImageFormats | None = None, components: Ideogram4ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ideogram4ImageGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["irodori_tts/audio.speech"], *, inputs: IrodoriTtsAudioSpeechInputs, params: IrodoriTtsAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: IrodoriTtsAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[IrodoriTtsAudioSpeechResult]: ...

    @overload
    def submit(self, kind: Literal["kandinsky_imagesr/image.upscale"], *, inputs: KandinskyImagesrImageUpscaleInputs, params: KandinskyImagesrImageUpscaleParams | None = None, formats: ImageFormats | None = None, components: KandinskyImagesrImageUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[KandinskyImagesrImageUpscaleResult]: ...

    @overload
    def submit(self, kind: Literal["krea2/image.generate"], *, inputs: Krea2ImageGenerateInputs, params: Krea2ImageGenerateParams | None = None, formats: ImageFormats | None = None, components: Krea2ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Krea2ImageGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["lama/image.inpaint"], *, inputs: LamaImageInpaintInputs, params: LamaImageInpaintParams | None = None, formats: ImageFormats | None = None, components: LamaImageInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[LamaImageInpaintResult]: ...

    @overload
    def submit(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ltx2VideoGenerateVideoFramesResult]: ...

    @overload
    def submit(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFramesFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ltx2VideoGenerateFramesResult]: ...

    @overload
    def submit(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFrameFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ltx2VideoGenerateFrameResult]: ...

    @overload
    def submit(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoAudioFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ltx2VideoGenerateAudioResult]: ...

    @overload
    def submit(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFormats | None = None, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ltx2VideoGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ltx2VideoGenerateResult | Ltx2VideoGenerateVideoFramesResult | Ltx2VideoGenerateFramesResult | Ltx2VideoGenerateFrameResult | Ltx2VideoGenerateAudioResult]: ...

    @overload
    def submit(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ltx2BaseVideoGenerateVideoFramesResult]: ...

    @overload
    def submit(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoFramesFormats, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ltx2BaseVideoGenerateFramesResult]: ...

    @overload
    def submit(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoFrameFormats, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ltx2BaseVideoGenerateFrameResult]: ...

    @overload
    def submit(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoAudioFormats, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ltx2BaseVideoGenerateAudioResult]: ...

    @overload
    def submit(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ltx2BaseVideoGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Ltx2BaseVideoGenerateResult | Ltx2BaseVideoGenerateVideoFramesResult | Ltx2BaseVideoGenerateFramesResult | Ltx2BaseVideoGenerateFrameResult | Ltx2BaseVideoGenerateAudioResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3VideoGenerateVideoFramesResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoFramesFormats, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3VideoGenerateFramesResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3VideoGenerateFrameResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoAudioFormats, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3VideoGenerateAudioResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3VideoGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3VideoGenerateResult | MinimaxH3VideoGenerateVideoFramesResult | MinimaxH3VideoGenerateFramesResult | MinimaxH3VideoGenerateFrameResult | MinimaxH3VideoGenerateAudioResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3BaseVideoGenerateVideoFramesResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoFramesFormats, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3BaseVideoGenerateFramesResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3BaseVideoGenerateFrameResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoAudioFormats, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3BaseVideoGenerateAudioResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3BaseVideoGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3BaseVideoGenerateResult | MinimaxH3BaseVideoGenerateVideoFramesResult | MinimaxH3BaseVideoGenerateFramesResult | MinimaxH3BaseVideoGenerateFrameResult | MinimaxH3BaseVideoGenerateAudioResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Ref2vaVideoGenerateVideoFramesResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFramesFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Ref2vaVideoGenerateFramesResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Ref2vaVideoGenerateFrameResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoAudioFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Ref2vaVideoGenerateAudioResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Ref2vaVideoGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Ref2vaVideoGenerateResult | MinimaxH3Ref2vaVideoGenerateVideoFramesResult | MinimaxH3Ref2vaVideoGenerateFramesResult | MinimaxH3Ref2vaVideoGenerateFrameResult | MinimaxH3Ref2vaVideoGenerateAudioResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Ref2vaBaseVideoGenerateVideoFramesResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoFramesFormats, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Ref2vaBaseVideoGenerateFramesResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Ref2vaBaseVideoGenerateFrameResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoAudioFormats, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Ref2vaBaseVideoGenerateAudioResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Ref2vaBaseVideoGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3Ref2vaBaseVideoGenerateResult | MinimaxH3Ref2vaBaseVideoGenerateVideoFramesResult | MinimaxH3Ref2vaBaseVideoGenerateFramesResult | MinimaxH3Ref2vaBaseVideoGenerateFrameResult | MinimaxH3Ref2vaBaseVideoGenerateAudioResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_h3_image/image.edit"], *, inputs: MinimaxH3ImageImageEditInputs, params: MinimaxH3ImageImageEditParams | None = None, formats: ImageFormats | None = None, components: MinimaxH3ImageImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxH3ImageImageEditResult]: ...

    @overload
    def submit(self, kind: Literal["minimax_music3/audio.generate"], *, inputs: MinimaxMusic3AudioGenerateInputs, params: MinimaxMusic3AudioGenerateParams | None = None, formats: AudioFormats | None = None, components: MinimaxMusic3AudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MinimaxMusic3AudioGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["moge2/image.geometry"], *, inputs: Moge2ImageGeometryInputs, params: Moge2ImageGeometryParams | None = None, formats: RasterFormats | None = None, components: Moge2ImageGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Moge2ImageGeometryResult]: ...

    @overload
    def submit(self, kind: Literal["moge3/image.geometry"], *, inputs: Moge3ImageGeometryInputs, params: Moge3ImageGeometryParams | None = None, formats: RasterFormats | None = None, components: Moge3ImageGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Moge3ImageGeometryResult]: ...

    @overload
    def submit(self, kind: Literal["moss_image/image.generate"], *, inputs: MossImageImageGenerateInputs, params: MossImageImageGenerateParams | None = None, formats: ImageFormats | None = None, components: MossImageImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MossImageImageGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["moss_soundeffect/audio.generate"], *, inputs: MossSoundeffectAudioGenerateInputs, params: MossSoundeffectAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: MossSoundeffectAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MossSoundeffectAudioGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["moss_transcribe_diarize/audio.transcribe"], *, inputs: MossTranscribeDiarizeAudioTranscribeInputs, params: MossTranscribeDiarizeAudioTranscribeParams | None = None, formats: TranscriptFormats | None = None, components: MossTranscribeDiarizeAudioTranscribeComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[MossTranscribeDiarizeAudioTranscribeResult]: ...

    @overload
    def submit(self, kind: Literal["nafnet/image.enhance"], *, inputs: NafnetImageEnhanceInputs, params: NafnetImageEnhanceParams | None = None, formats: ImageFormats | None = None, components: NafnetImageEnhanceComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[NafnetImageEnhanceResult]: ...

    @overload
    def submit(self, kind: Literal["nafnet:deblur/image.enhance"], *, inputs: NafnetDeblurImageEnhanceInputs, params: NafnetDeblurImageEnhanceParams | None = None, formats: ImageFormats | None = None, components: NafnetDeblurImageEnhanceComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[NafnetDeblurImageEnhanceResult]: ...

    @overload
    def submit(self, kind: Literal["qwen3_asr/audio.transcribe"], *, inputs: Qwen3AsrAudioTranscribeInputs, params: Qwen3AsrAudioTranscribeParams | None = None, formats: TranscriptFormats | None = None, components: Qwen3AsrAudioTranscribeComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Qwen3AsrAudioTranscribeResult]: ...

    @overload
    def submit(self, kind: Literal["qwen3_tts/audio.speech"], *, inputs: Qwen3TtsAudioSpeechInputs, params: Qwen3TtsAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Qwen3TtsAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Qwen3TtsAudioSpeechResult]: ...

    @overload
    def submit(self, kind: Literal["qwen3_tts:voicedesign/audio.speech"], *, inputs: Qwen3TtsVoicedesignAudioSpeechInputs, params: Qwen3TtsVoicedesignAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Qwen3TtsVoicedesignAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Qwen3TtsVoicedesignAudioSpeechResult]: ...

    @overload
    def submit(self, kind: Literal["qwen_image2_1/image.edit"], *, inputs: QwenImage21ImageEditInputs, params: QwenImage21ImageEditParams | None = None, formats: ImageFormats | None = None, components: QwenImage21ImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[QwenImage21ImageEditResult]: ...

    @overload
    def submit(self, kind: Literal["qwen_image2_1/image.generate"], *, inputs: QwenImage21ImageGenerateInputs, params: QwenImage21ImageGenerateParams | None = None, formats: ImageFormats | None = None, components: QwenImage21ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[QwenImage21ImageGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["real_cugan/image.upscale"], *, inputs: RealCuganImageUpscaleInputs, params: RealCuganImageUpscaleParams | None = None, formats: ImageFormats | None = None, components: RealCuganImageUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RealCuganImageUpscaleResult]: ...

    @overload
    def submit(self, kind: Literal["realesrgan/image.upscale"], *, inputs: RealesrganImageUpscaleInputs, params: RealesrganImageUpscaleParams | None = None, formats: ImageFormats | None = None, components: RealesrganImageUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RealesrganImageUpscaleResult]: ...

    @overload
    def submit(self, kind: Literal["realesrgan:animevideov3/image.upscale"], *, inputs: RealesrganAnimevideov3ImageUpscaleInputs, params: RealesrganAnimevideov3ImageUpscaleParams | None = None, formats: ImageFormats | None = None, components: RealesrganAnimevideov3ImageUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RealesrganAnimevideov3ImageUpscaleResult]: ...

    @overload
    def submit(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoAndFramesFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RelayVsrVideoUpscaleVideoFramesResult]: ...

    @overload
    def submit(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFramesFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RelayVsrVideoUpscaleFramesResult]: ...

    @overload
    def submit(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFrameFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RelayVsrVideoUpscaleFrameResult]: ...

    @overload
    def submit(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoAudioFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RelayVsrVideoUpscaleAudioResult]: ...

    @overload
    def submit(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFormats | None = None, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RelayVsrVideoUpscaleResult]: ...

    @overload
    def submit(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RelayVsrVideoUpscaleResult | RelayVsrVideoUpscaleVideoFramesResult | RelayVsrVideoUpscaleFramesResult | RelayVsrVideoUpscaleFrameResult | RelayVsrVideoUpscaleAudioResult]: ...

    @overload
    def submit(self, kind: Literal["rf_detr/image.detect"], *, inputs: RfDetrImageDetectInputs, params: RfDetrImageDetectParams | None = None, formats: DetectionsFormats | None = None, components: RfDetrImageDetectComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RfDetrImageDetectResult]: ...

    @overload
    def submit(self, kind: Literal["rf_detr/video.track"], *, inputs: RfDetrVideoTrackInputs, params: RfDetrVideoTrackParams | None = None, formats: TracksFormats | None = None, components: RfDetrVideoTrackComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RfDetrVideoTrackResult]: ...

    @overload
    def submit(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoAndFramesFormats, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RifeVideoInterpolateVideoFramesResult]: ...

    @overload
    def submit(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoFramesFormats, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RifeVideoInterpolateFramesResult]: ...

    @overload
    def submit(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoFrameFormats, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RifeVideoInterpolateFrameResult]: ...

    @overload
    def submit(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoAudioFormats, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RifeVideoInterpolateAudioResult]: ...

    @overload
    def submit(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoFormats | None = None, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RifeVideoInterpolateResult]: ...

    @overload
    def submit(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RifeVideoInterpolateResult | RifeVideoInterpolateVideoFramesResult | RifeVideoInterpolateFramesResult | RifeVideoInterpolateFrameResult | RifeVideoInterpolateAudioResult]: ...

    @overload
    def submit(self, kind: Literal["rtmw/image.pose"], *, inputs: RtmwImagePoseInputs, params: RtmwImagePoseParams | None = None, formats: PosesFormats | None = None, components: RtmwImagePoseComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[RtmwImagePoseResult]: ...

    @overload
    def submit(self, kind: Literal["sam/image.segment"], *, inputs: SamImageSegmentInputs, params: SamImageSegmentParams | None = None, formats: ImageFormats | None = None, components: SamImageSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[SamImageSegmentResult]: ...

    @overload
    def submit(self, kind: Literal["sam2_1/image.segment"], *, inputs: Sam21ImageSegmentInputs, params: Sam21ImageSegmentParams | None = None, formats: ImageFormats | None = None, components: Sam21ImageSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Sam21ImageSegmentResult]: ...

    @overload
    def submit(self, kind: Literal["sam2_1/video.segment"], *, inputs: Sam21VideoSegmentInputs, params: Sam21VideoSegmentParams | None = None, formats: VideoAndFramesFormats, components: Sam21VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Sam21VideoSegmentVideoFramesResult]: ...

    @overload
    def submit(self, kind: Literal["sam2_1/video.segment"], *, inputs: Sam21VideoSegmentInputs, params: Sam21VideoSegmentParams | None = None, formats: VideoFramesFormats, components: Sam21VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Sam21VideoSegmentFramesResult]: ...

    @overload
    def submit(self, kind: Literal["sam2_1/video.segment"], *, inputs: Sam21VideoSegmentInputs, params: Sam21VideoSegmentParams | None = None, formats: VideoFrameFormats, components: Sam21VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Sam21VideoSegmentFrameResult]: ...

    @overload
    def submit(self, kind: Literal["sam2_1/video.segment"], *, inputs: Sam21VideoSegmentInputs, params: Sam21VideoSegmentParams | None = None, formats: VideoFormats | None = None, components: Sam21VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Sam21VideoSegmentResult]: ...

    @overload
    def submit(self, kind: Literal["sam2_1/video.segment"], *, inputs: Sam21VideoSegmentInputs, params: Sam21VideoSegmentParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats, components: Sam21VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Sam21VideoSegmentResult | Sam21VideoSegmentVideoFramesResult | Sam21VideoSegmentFramesResult | Sam21VideoSegmentFrameResult]: ...

    @overload
    def submit(self, kind: Literal["sam3/image.segment"], *, inputs: Sam3ImageSegmentInputs, params: Sam3ImageSegmentParams | None = None, formats: DetectionsFormats | None = None, components: Sam3ImageSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Sam3ImageSegmentResult]: ...

    @overload
    def submit(self, kind: Literal["sam3_1/image.segment"], *, inputs: Sam31ImageSegmentInputs, params: Sam31ImageSegmentParams | None = None, formats: DetectionsFormats | None = None, components: Sam31ImageSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Sam31ImageSegmentResult]: ...

    @overload
    def submit(self, kind: Literal["sam3_1/video.segment"], *, inputs: Sam31VideoSegmentInputs, params: Sam31VideoSegmentParams | None = None, formats: VideoAndFramesFormats, components: Sam31VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Sam31VideoSegmentVideoFramesResult]: ...

    @overload
    def submit(self, kind: Literal["sam3_1/video.segment"], *, inputs: Sam31VideoSegmentInputs, params: Sam31VideoSegmentParams | None = None, formats: VideoFramesFormats, components: Sam31VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Sam31VideoSegmentFramesResult]: ...

    @overload
    def submit(self, kind: Literal["sam3_1/video.segment"], *, inputs: Sam31VideoSegmentInputs, params: Sam31VideoSegmentParams | None = None, formats: VideoFrameFormats, components: Sam31VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Sam31VideoSegmentFrameResult]: ...

    @overload
    def submit(self, kind: Literal["sam3_1/video.segment"], *, inputs: Sam31VideoSegmentInputs, params: Sam31VideoSegmentParams | None = None, formats: VideoFormats | None = None, components: Sam31VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Sam31VideoSegmentResult]: ...

    @overload
    def submit(self, kind: Literal["sam3_1/video.segment"], *, inputs: Sam31VideoSegmentInputs, params: Sam31VideoSegmentParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats, components: Sam31VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Sam31VideoSegmentResult | Sam31VideoSegmentVideoFramesResult | Sam31VideoSegmentFramesResult | Sam31VideoSegmentFrameResult]: ...

    @overload
    def submit(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoAndFramesFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Seedvr2VideoUpscaleVideoFramesResult]: ...

    @overload
    def submit(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFramesFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Seedvr2VideoUpscaleFramesResult]: ...

    @overload
    def submit(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFrameFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Seedvr2VideoUpscaleFrameResult]: ...

    @overload
    def submit(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoAudioFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Seedvr2VideoUpscaleAudioResult]: ...

    @overload
    def submit(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFormats | None = None, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Seedvr2VideoUpscaleResult]: ...

    @overload
    def submit(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Seedvr2VideoUpscaleResult | Seedvr2VideoUpscaleVideoFramesResult | Seedvr2VideoUpscaleFramesResult | Seedvr2VideoUpscaleFrameResult | Seedvr2VideoUpscaleAudioResult]: ...

    @overload
    def submit(self, kind: Literal["sidon/audio.enhance"], *, inputs: SidonAudioEnhanceInputs, params: SidonAudioEnhanceParams | None = None, formats: AudioFormats | None = None, components: SidonAudioEnhanceComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[SidonAudioEnhanceResult]: ...

    @overload
    def submit(self, kind: Literal["siglip2/image.embed"], *, inputs: Siglip2ImageEmbedInputs, params: Siglip2ImageEmbedParams | None = None, formats: EmbeddingFormats | None = None, components: Siglip2ImageEmbedComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Siglip2ImageEmbedResult]: ...

    @overload
    def submit(self, kind: Literal["siglip2/text.embed"], *, inputs: Siglip2TextEmbedInputs, params: Siglip2TextEmbedParams | None = None, formats: EmbeddingFormats | None = None, components: Siglip2TextEmbedComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Siglip2TextEmbedResult]: ...

    @overload
    def submit(self, kind: Literal["stable_audio/audio.generate"], *, inputs: StableAudioAudioGenerateInputs, params: StableAudioAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: StableAudioAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[StableAudioAudioGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["transnet2/video.shots"], *, inputs: Transnet2VideoShotsInputs, params: Transnet2VideoShotsParams | None = None, formats: ShotsFormats | None = None, components: Transnet2VideoShotsComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Transnet2VideoShotsResult]: ...

    @overload
    def submit(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoAndFramesFormats, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[VideoDepthAnythingVideoGeometryVideoFramesResult]: ...

    @overload
    def submit(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoFramesFormats, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[VideoDepthAnythingVideoGeometryFramesResult]: ...

    @overload
    def submit(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoFrameFormats, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[VideoDepthAnythingVideoGeometryFrameResult]: ...

    @overload
    def submit(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoRasterFormats, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[VideoDepthAnythingVideoGeometryRasterResult]: ...

    @overload
    def submit(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoFormats | None = None, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[VideoDepthAnythingVideoGeometryResult]: ...

    @overload
    def submit(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoRasterFormats, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[VideoDepthAnythingVideoGeometryResult | VideoDepthAnythingVideoGeometryVideoFramesResult | VideoDepthAnythingVideoGeometryFramesResult | VideoDepthAnythingVideoGeometryFrameResult | VideoDepthAnythingVideoGeometryRasterResult]: ...

    @overload
    def submit(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoAndFramesFormats, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[VideoDepthAnythingMetricVideoGeometryVideoFramesResult]: ...

    @overload
    def submit(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoFramesFormats, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[VideoDepthAnythingMetricVideoGeometryFramesResult]: ...

    @overload
    def submit(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoFrameFormats, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[VideoDepthAnythingMetricVideoGeometryFrameResult]: ...

    @overload
    def submit(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoRasterFormats, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[VideoDepthAnythingMetricVideoGeometryRasterResult]: ...

    @overload
    def submit(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoFormats | None = None, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[VideoDepthAnythingMetricVideoGeometryResult]: ...

    @overload
    def submit(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoRasterFormats, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[VideoDepthAnythingMetricVideoGeometryResult | VideoDepthAnythingMetricVideoGeometryVideoFramesResult | VideoDepthAnythingMetricVideoGeometryFramesResult | VideoDepthAnythingMetricVideoGeometryFrameResult | VideoDepthAnythingMetricVideoGeometryRasterResult]: ...

    @overload
    def submit(self, kind: Literal["videomae/video.classify"], *, inputs: VideomaeVideoClassifyInputs, params: VideomaeVideoClassifyParams | None = None, formats: ClassesFormats | None = None, components: VideomaeVideoClassifyComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[VideomaeVideoClassifyResult]: ...

    @overload
    def submit(self, kind: Literal["videoprism/text.embed"], *, inputs: VideoprismTextEmbedInputs, params: VideoprismTextEmbedParams | None = None, formats: EmbeddingFormats | None = None, components: VideoprismTextEmbedComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[VideoprismTextEmbedResult]: ...

    @overload
    def submit(self, kind: Literal["videoprism/video.embed"], *, inputs: VideoprismVideoEmbedInputs, params: VideoprismVideoEmbedParams | None = None, formats: EmbeddingFormats | None = None, components: VideoprismVideoEmbedComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[VideoprismVideoEmbedResult]: ...

    @overload
    def submit(self, kind: Literal["vitmatte/image.matte"], *, inputs: VitmatteImageMatteInputs, params: VitmatteImageMatteParams | None = None, formats: ImageFormats | None = None, components: VitmatteImageMatteComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[VitmatteImageMatteResult]: ...

    @overload
    def submit(self, kind: Literal["voice_isolator/audio.enhance"], *, inputs: VoiceIsolatorAudioEnhanceInputs, params: VoiceIsolatorAudioEnhanceParams | None = None, formats: AudioFormats | None = None, components: VoiceIsolatorAudioEnhanceComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[VoiceIsolatorAudioEnhanceResult]: ...

    @overload
    def submit(self, kind: Literal["voxcpm2/audio.speech"], *, inputs: Voxcpm2AudioSpeechInputs, params: Voxcpm2AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Voxcpm2AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Voxcpm2AudioSpeechResult]: ...

    @overload
    def submit(self, kind: Literal["yue2/audio.generate"], *, inputs: Yue2AudioGenerateInputs, params: Yue2AudioGenerateParams | None = None, formats: AudioFormats | None = None, components: Yue2AudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Yue2AudioGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["yunet/image.detect_face"], *, inputs: YunetImageDetectFaceInputs, params: YunetImageDetectFaceParams | None = None, formats: FacesFormats | None = None, components: YunetImageDetectFaceComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[YunetImageDetectFaceResult]: ...

    @overload
    def submit(self, kind: Literal["z_image/image.generate"], *, inputs: ZImageImageGenerateInputs, params: ZImageImageGenerateParams | None = None, formats: ImageFormats | None = None, components: ZImageImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[ZImageImageGenerateResult]: ...

    @overload
    def submit(self, kind: Literal["zonos2/audio.speech"], *, inputs: Zonos2AudioSpeechInputs, params: Zonos2AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Zonos2AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Zonos2AudioSpeechResult]: ...

    @overload
    def submit(self, kind: Literal["zonos3/audio.speech"], *, inputs: Zonos3AudioSpeechInputs, params: Zonos3AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Zonos3AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[Zonos3AudioSpeechResult]: ...

    def submit(self, kind: str, *, inputs: Mapping[str, Any], params: Mapping[str, Any] | None = None, formats: Mapping[str, Any] | None = None, components: Mapping[str, Any] | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Any:
        """Submits a job and returns its `Job` at once. Takes the arguments of `run`."""
        return self._submit(kind, inputs=inputs, params=params, formats=formats, components=components, id=id, on_progress=on_progress, on_log=on_log)

    @overload
    def fetch(self, kind: Literal["ace_step/audio.generate"], *, components: AceStepAudioGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["anima/image.generate"], *, components: AnimaImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["anyline/image.lineart"], *, components: AnylineImageLineartComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["beat_this/audio.beats"], *, components: BeatThisAudioBeatsComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["ben2/image.matte"], *, components: Ben2ImageMatteComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["birefnet/image.matte"], *, components: BirefnetImageMatteComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["birefnet:matting/image.matte"], *, components: BirefnetMattingImageMatteComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["bs_roformer/audio.separate"], *, components: BsRoformerAudioSeparateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["cohere_asr2/audio.transcribe"], *, components: CohereAsr2AudioTranscribeComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["cotracker3/video.track_points"], *, components: Cotracker3VideoTrackPointsComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["ddcolor/image.colorize"], *, components: DdcolorImageColorizeComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["depth_anything3/image.geometry"], *, components: DepthAnything3ImageGeometryComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["depth_anything3:video/video.reconstruct"], *, components: DepthAnything3VideoVideoReconstructComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["dinov2/image.embed"], *, components: Dinov2ImageEmbedComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["dwpose/image.pose"], *, components: DwposeImagePoseComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["fgt/video.inpaint"], *, components: FgtVideoInpaintComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["fibo2/image.edit"], *, components: Fibo2ImageEditComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["fibo2/image.generate"], *, components: Fibo2ImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["fish_drama3/audio.speech"], *, components: FishDrama3AudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["flux3/image.edit"], *, components: Flux3ImageEditComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["flux3/image.generate"], *, components: Flux3ImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["git/image.caption"], *, components: GitImageCaptionComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["git:vatex/video.caption"], *, components: GitVatexVideoCaptionComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["htdemucs/audio.separate"], *, components: HtdemucsAudioSeparateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["ideogram4/image.generate"], *, components: Ideogram4ImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["irodori_tts/audio.speech"], *, components: IrodoriTtsAudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["kandinsky_imagesr/image.upscale"], *, components: KandinskyImagesrImageUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["krea2/image.generate"], *, components: Krea2ImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["lama/image.inpaint"], *, components: LamaImageInpaintComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["ltx2/video.generate"], *, components: Ltx2VideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["ltx2:base/video.generate"], *, components: Ltx2BaseVideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["minimax_h3/video.generate"], *, components: MinimaxH3VideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["minimax_h3:base/video.generate"], *, components: MinimaxH3BaseVideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["minimax_h3_image/image.edit"], *, components: MinimaxH3ImageImageEditComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["minimax_music3/audio.generate"], *, components: MinimaxMusic3AudioGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["moge2/image.geometry"], *, components: Moge2ImageGeometryComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["moge3/image.geometry"], *, components: Moge3ImageGeometryComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["moss_image/image.generate"], *, components: MossImageImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["moss_soundeffect/audio.generate"], *, components: MossSoundeffectAudioGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["moss_transcribe_diarize/audio.transcribe"], *, components: MossTranscribeDiarizeAudioTranscribeComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["nafnet/image.enhance"], *, components: NafnetImageEnhanceComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["nafnet:deblur/image.enhance"], *, components: NafnetDeblurImageEnhanceComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["qwen3_asr/audio.transcribe"], *, components: Qwen3AsrAudioTranscribeComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["qwen3_tts/audio.speech"], *, components: Qwen3TtsAudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["qwen3_tts:voicedesign/audio.speech"], *, components: Qwen3TtsVoicedesignAudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["qwen_image2_1/image.edit"], *, components: QwenImage21ImageEditComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["qwen_image2_1/image.generate"], *, components: QwenImage21ImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["real_cugan/image.upscale"], *, components: RealCuganImageUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["realesrgan/image.upscale"], *, components: RealesrganImageUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["realesrgan:animevideov3/image.upscale"], *, components: RealesrganAnimevideov3ImageUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["relay_vsr/video.upscale"], *, components: RelayVsrVideoUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["rf_detr/image.detect"], *, components: RfDetrImageDetectComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["rf_detr/video.track"], *, components: RfDetrVideoTrackComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["rife/video.interpolate"], *, components: RifeVideoInterpolateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["rtmw/image.pose"], *, components: RtmwImagePoseComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["sam/image.segment"], *, components: SamImageSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["sam2_1/image.segment"], *, components: Sam21ImageSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["sam2_1/video.segment"], *, components: Sam21VideoSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["sam3/image.segment"], *, components: Sam3ImageSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["sam3_1/image.segment"], *, components: Sam31ImageSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["sam3_1/video.segment"], *, components: Sam31VideoSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["seedvr2/video.upscale"], *, components: Seedvr2VideoUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["sidon/audio.enhance"], *, components: SidonAudioEnhanceComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["siglip2/image.embed"], *, components: Siglip2ImageEmbedComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["siglip2/text.embed"], *, components: Siglip2TextEmbedComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["stable_audio/audio.generate"], *, components: StableAudioAudioGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["transnet2/video.shots"], *, components: Transnet2VideoShotsComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["video_depth_anything/video.geometry"], *, components: VideoDepthAnythingVideoGeometryComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["videomae/video.classify"], *, components: VideomaeVideoClassifyComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["videoprism/text.embed"], *, components: VideoprismTextEmbedComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["videoprism/video.embed"], *, components: VideoprismVideoEmbedComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["vitmatte/image.matte"], *, components: VitmatteImageMatteComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["voice_isolator/audio.enhance"], *, components: VoiceIsolatorAudioEnhanceComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["voxcpm2/audio.speech"], *, components: Voxcpm2AudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["yue2/audio.generate"], *, components: Yue2AudioGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["yunet/image.detect_face"], *, components: YunetImageDetectFaceComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["z_image/image.generate"], *, components: ZImageImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["zonos2/audio.speech"], *, components: Zonos2AudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    def fetch(self, kind: Literal["zonos3/audio.speech"], *, components: Zonos3AudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    def fetch(self, kind: str, *, components: Mapping[str, Any] | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None:
        """Downloads the weights `kind` loads, the defaults with `components` in their place, without
        running the model, and waits for it. `verify` computes the SHA-256 of each weight already in `model_dir`
        instead of trusting its record. Takes the job options of `run`."""
        self._fetch(kind, components=components, verify=verify, id=id, on_progress=on_progress, on_log=on_log)

    @overload
    def submit_fetch(self, kind: Literal["ace_step/audio.generate"], *, components: AceStepAudioGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["anima/image.generate"], *, components: AnimaImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["anyline/image.lineart"], *, components: AnylineImageLineartComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["beat_this/audio.beats"], *, components: BeatThisAudioBeatsComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["ben2/image.matte"], *, components: Ben2ImageMatteComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["birefnet/image.matte"], *, components: BirefnetImageMatteComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["birefnet:matting/image.matte"], *, components: BirefnetMattingImageMatteComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["bs_roformer/audio.separate"], *, components: BsRoformerAudioSeparateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["cohere_asr2/audio.transcribe"], *, components: CohereAsr2AudioTranscribeComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["cotracker3/video.track_points"], *, components: Cotracker3VideoTrackPointsComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["ddcolor/image.colorize"], *, components: DdcolorImageColorizeComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["depth_anything3/image.geometry"], *, components: DepthAnything3ImageGeometryComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["depth_anything3:video/video.reconstruct"], *, components: DepthAnything3VideoVideoReconstructComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["dinov2/image.embed"], *, components: Dinov2ImageEmbedComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["dwpose/image.pose"], *, components: DwposeImagePoseComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["fgt/video.inpaint"], *, components: FgtVideoInpaintComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["fibo2/image.edit"], *, components: Fibo2ImageEditComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["fibo2/image.generate"], *, components: Fibo2ImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["fish_drama3/audio.speech"], *, components: FishDrama3AudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["flux3/image.edit"], *, components: Flux3ImageEditComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["flux3/image.generate"], *, components: Flux3ImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["git/image.caption"], *, components: GitImageCaptionComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["git:vatex/video.caption"], *, components: GitVatexVideoCaptionComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["htdemucs/audio.separate"], *, components: HtdemucsAudioSeparateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["ideogram4/image.generate"], *, components: Ideogram4ImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["irodori_tts/audio.speech"], *, components: IrodoriTtsAudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["kandinsky_imagesr/image.upscale"], *, components: KandinskyImagesrImageUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["krea2/image.generate"], *, components: Krea2ImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["lama/image.inpaint"], *, components: LamaImageInpaintComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["ltx2/video.generate"], *, components: Ltx2VideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["ltx2:base/video.generate"], *, components: Ltx2BaseVideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["minimax_h3/video.generate"], *, components: MinimaxH3VideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["minimax_h3:base/video.generate"], *, components: MinimaxH3BaseVideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["minimax_h3_image/image.edit"], *, components: MinimaxH3ImageImageEditComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["minimax_music3/audio.generate"], *, components: MinimaxMusic3AudioGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["moge2/image.geometry"], *, components: Moge2ImageGeometryComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["moge3/image.geometry"], *, components: Moge3ImageGeometryComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["moss_image/image.generate"], *, components: MossImageImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["moss_soundeffect/audio.generate"], *, components: MossSoundeffectAudioGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["moss_transcribe_diarize/audio.transcribe"], *, components: MossTranscribeDiarizeAudioTranscribeComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["nafnet/image.enhance"], *, components: NafnetImageEnhanceComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["nafnet:deblur/image.enhance"], *, components: NafnetDeblurImageEnhanceComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["qwen3_asr/audio.transcribe"], *, components: Qwen3AsrAudioTranscribeComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["qwen3_tts/audio.speech"], *, components: Qwen3TtsAudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["qwen3_tts:voicedesign/audio.speech"], *, components: Qwen3TtsVoicedesignAudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["qwen_image2_1/image.edit"], *, components: QwenImage21ImageEditComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["qwen_image2_1/image.generate"], *, components: QwenImage21ImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["real_cugan/image.upscale"], *, components: RealCuganImageUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["realesrgan/image.upscale"], *, components: RealesrganImageUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["realesrgan:animevideov3/image.upscale"], *, components: RealesrganAnimevideov3ImageUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["relay_vsr/video.upscale"], *, components: RelayVsrVideoUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["rf_detr/image.detect"], *, components: RfDetrImageDetectComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["rf_detr/video.track"], *, components: RfDetrVideoTrackComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["rife/video.interpolate"], *, components: RifeVideoInterpolateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["rtmw/image.pose"], *, components: RtmwImagePoseComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["sam/image.segment"], *, components: SamImageSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["sam2_1/image.segment"], *, components: Sam21ImageSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["sam2_1/video.segment"], *, components: Sam21VideoSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["sam3/image.segment"], *, components: Sam3ImageSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["sam3_1/image.segment"], *, components: Sam31ImageSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["sam3_1/video.segment"], *, components: Sam31VideoSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["seedvr2/video.upscale"], *, components: Seedvr2VideoUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["sidon/audio.enhance"], *, components: SidonAudioEnhanceComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["siglip2/image.embed"], *, components: Siglip2ImageEmbedComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["siglip2/text.embed"], *, components: Siglip2TextEmbedComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["stable_audio/audio.generate"], *, components: StableAudioAudioGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["transnet2/video.shots"], *, components: Transnet2VideoShotsComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["video_depth_anything/video.geometry"], *, components: VideoDepthAnythingVideoGeometryComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["videomae/video.classify"], *, components: VideomaeVideoClassifyComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["videoprism/text.embed"], *, components: VideoprismTextEmbedComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["videoprism/video.embed"], *, components: VideoprismVideoEmbedComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["vitmatte/image.matte"], *, components: VitmatteImageMatteComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["voice_isolator/audio.enhance"], *, components: VoiceIsolatorAudioEnhanceComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["voxcpm2/audio.speech"], *, components: Voxcpm2AudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["yue2/audio.generate"], *, components: Yue2AudioGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["yunet/image.detect_face"], *, components: YunetImageDetectFaceComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["z_image/image.generate"], *, components: ZImageImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["zonos2/audio.speech"], *, components: Zonos2AudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    @overload
    def submit_fetch(self, kind: Literal["zonos3/audio.speech"], *, components: Zonos3AudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]: ...

    def submit_fetch(self, kind: str, *, components: Mapping[str, Any] | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]:
        """Submits the job of `fetch` and returns its `Job` at once."""
        return self._submit_fetch(kind, components=components, verify=verify, id=id, on_progress=on_progress, on_log=on_log)

    def _run_kind(self, kind: str, *, inputs: Mapping[str, Any], params: Mapping[str, Any] | None = None, formats: Mapping[str, Any] | None = None, components: Mapping[str, Any] | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Any:
        raise NotImplementedError

    def _submit(self, kind: str, *, inputs: Mapping[str, Any], params: Mapping[str, Any] | None = None, formats: Mapping[str, Any] | None = None, components: Mapping[str, Any] | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Any:
        raise NotImplementedError

    def _fetch(self, kind: str, *, components: Mapping[str, Any] | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None:
        raise NotImplementedError

    def _submit_fetch(self, kind: str, *, components: Mapping[str, Any] | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Job[None]:
        raise NotImplementedError


__all__ = [
    "AceStepAudioGenerateComponents",
    "AceStepAudioGenerateInputs",
    "AceStepAudioGenerateModel",
    "AceStepAudioGenerateParams",
    "AceStepAudioGenerateResult",
    "AnimaImageGenerateComponents",
    "AnimaImageGenerateInputs",
    "AnimaImageGenerateModel",
    "AnimaImageGenerateParams",
    "AnimaImageGenerateResult",
    "AnylineImageLineartComponents",
    "AnylineImageLineartInputs",
    "AnylineImageLineartModel",
    "AnylineImageLineartParams",
    "AnylineImageLineartResult",
    "AudioFormats",
    "BeatThisAudioBeatsComponents",
    "BeatThisAudioBeatsInputs",
    "BeatThisAudioBeatsModel",
    "BeatThisAudioBeatsParams",
    "BeatThisAudioBeatsResult",
    "BeatsFormats",
    "Ben2ImageMatteComponents",
    "Ben2ImageMatteInputs",
    "Ben2ImageMatteModel",
    "Ben2ImageMatteParams",
    "Ben2ImageMatteResult",
    "BirefnetImageMatteComponents",
    "BirefnetImageMatteInputs",
    "BirefnetImageMatteModel",
    "BirefnetImageMatteParams",
    "BirefnetImageMatteResult",
    "BirefnetMattingImageMatteComponents",
    "BirefnetMattingImageMatteInputs",
    "BirefnetMattingImageMatteModel",
    "BirefnetMattingImageMatteParams",
    "BirefnetMattingImageMatteResult",
    "Box",
    "BsRoformerAudioSeparateComponents",
    "BsRoformerAudioSeparateInputs",
    "BsRoformerAudioSeparateModel",
    "BsRoformerAudioSeparateParams",
    "BsRoformerAudioSeparateResult",
    "CaptionFormats",
    "ClassesFormats",
    "CohereAsr2AudioTranscribeComponents",
    "CohereAsr2AudioTranscribeInputs",
    "CohereAsr2AudioTranscribeModel",
    "CohereAsr2AudioTranscribeParams",
    "CohereAsr2AudioTranscribeResult",
    "Component",
    "ComponentWithLoras",
    "Cotracker3VideoTrackPointsComponents",
    "Cotracker3VideoTrackPointsInputs",
    "Cotracker3VideoTrackPointsModel",
    "Cotracker3VideoTrackPointsParams",
    "Cotracker3VideoTrackPointsResult",
    "DdcolorImageColorizeComponents",
    "DdcolorImageColorizeInputs",
    "DdcolorImageColorizeModel",
    "DdcolorImageColorizeParams",
    "DdcolorImageColorizeResult",
    "DepthAnything3ImageGeometryComponents",
    "DepthAnything3ImageGeometryInputs",
    "DepthAnything3ImageGeometryModel",
    "DepthAnything3ImageGeometryParams",
    "DepthAnything3ImageGeometryResult",
    "DepthAnything3VideoVideoReconstructComponents",
    "DepthAnything3VideoVideoReconstructInputs",
    "DepthAnything3VideoVideoReconstructModel",
    "DepthAnything3VideoVideoReconstructParams",
    "DepthAnything3VideoVideoReconstructResult",
    "DetectionsFormats",
    "Dinov2ImageEmbedComponents",
    "Dinov2ImageEmbedInputs",
    "Dinov2ImageEmbedModel",
    "Dinov2ImageEmbedParams",
    "Dinov2ImageEmbedResult",
    "DwposeImagePoseComponents",
    "DwposeImagePoseInputs",
    "DwposeImagePoseModel",
    "DwposeImagePoseParams",
    "DwposeImagePoseResult",
    "EmbeddingFormats",
    "ErrorCode",
    "FacesFormats",
    "FgtVideoInpaintAudioResult",
    "FgtVideoInpaintComponents",
    "FgtVideoInpaintFrameResult",
    "FgtVideoInpaintFramesResult",
    "FgtVideoInpaintInputs",
    "FgtVideoInpaintModel",
    "FgtVideoInpaintParams",
    "FgtVideoInpaintResult",
    "FgtVideoInpaintVideoFramesResult",
    "Fibo2ImageEditComponents",
    "Fibo2ImageEditInputs",
    "Fibo2ImageEditModel",
    "Fibo2ImageEditParams",
    "Fibo2ImageEditResult",
    "Fibo2ImageGenerateComponents",
    "Fibo2ImageGenerateInputs",
    "Fibo2ImageGenerateModel",
    "Fibo2ImageGenerateParams",
    "Fibo2ImageGenerateResult",
    "FishDrama3AudioSpeechComponents",
    "FishDrama3AudioSpeechInputs",
    "FishDrama3AudioSpeechModel",
    "FishDrama3AudioSpeechParams",
    "FishDrama3AudioSpeechResult",
    "Flux3ImageEditComponents",
    "Flux3ImageEditInputs",
    "Flux3ImageEditModel",
    "Flux3ImageEditParams",
    "Flux3ImageEditResult",
    "Flux3ImageGenerateComponents",
    "Flux3ImageGenerateInputs",
    "Flux3ImageGenerateModel",
    "Flux3ImageGenerateParams",
    "Flux3ImageGenerateResult",
    "GitImageCaptionComponents",
    "GitImageCaptionInputs",
    "GitImageCaptionModel",
    "GitImageCaptionParams",
    "GitImageCaptionResult",
    "GitVatexVideoCaptionComponents",
    "GitVatexVideoCaptionInputs",
    "GitVatexVideoCaptionModel",
    "GitVatexVideoCaptionParams",
    "GitVatexVideoCaptionResult",
    "GuideMedia",
    "HtdemucsAudioSeparateComponents",
    "HtdemucsAudioSeparateInputs",
    "HtdemucsAudioSeparateModel",
    "HtdemucsAudioSeparateParams",
    "HtdemucsAudioSeparateResult",
    "Ideogram4ImageGenerateComponents",
    "Ideogram4ImageGenerateInputs",
    "Ideogram4ImageGenerateModel",
    "Ideogram4ImageGenerateParams",
    "Ideogram4ImageGenerateResult",
    "ImageFormats",
    "IrodoriTtsAudioSpeechComponents",
    "IrodoriTtsAudioSpeechInputs",
    "IrodoriTtsAudioSpeechModel",
    "IrodoriTtsAudioSpeechParams",
    "IrodoriTtsAudioSpeechResult",
    "KandinskyImagesrImageUpscaleComponents",
    "KandinskyImagesrImageUpscaleInputs",
    "KandinskyImagesrImageUpscaleModel",
    "KandinskyImagesrImageUpscaleParams",
    "KandinskyImagesrImageUpscaleResult",
    "Kind",
    "Krea2ImageGenerateComponents",
    "Krea2ImageGenerateInputs",
    "Krea2ImageGenerateModel",
    "Krea2ImageGenerateParams",
    "Krea2ImageGenerateResult",
    "LamaImageInpaintComponents",
    "LamaImageInpaintInputs",
    "LamaImageInpaintModel",
    "LamaImageInpaintParams",
    "LamaImageInpaintResult",
    "Lora",
    "Ltx2BaseVideoGenerateAudioResult",
    "Ltx2BaseVideoGenerateComponents",
    "Ltx2BaseVideoGenerateFrameResult",
    "Ltx2BaseVideoGenerateFramesResult",
    "Ltx2BaseVideoGenerateInputs",
    "Ltx2BaseVideoGenerateModel",
    "Ltx2BaseVideoGenerateParams",
    "Ltx2BaseVideoGenerateResult",
    "Ltx2BaseVideoGenerateVideoFramesResult",
    "Ltx2VideoGenerateAudioResult",
    "Ltx2VideoGenerateComponents",
    "Ltx2VideoGenerateFrameResult",
    "Ltx2VideoGenerateFramesResult",
    "Ltx2VideoGenerateInputs",
    "Ltx2VideoGenerateModel",
    "Ltx2VideoGenerateParams",
    "Ltx2VideoGenerateResult",
    "Ltx2VideoGenerateVideoFramesResult",
    "Media",
    "MinimaxH3BaseVideoGenerateAudioResult",
    "MinimaxH3BaseVideoGenerateComponents",
    "MinimaxH3BaseVideoGenerateFrameResult",
    "MinimaxH3BaseVideoGenerateFramesResult",
    "MinimaxH3BaseVideoGenerateInputs",
    "MinimaxH3BaseVideoGenerateModel",
    "MinimaxH3BaseVideoGenerateParams",
    "MinimaxH3BaseVideoGenerateResult",
    "MinimaxH3BaseVideoGenerateVideoFramesResult",
    "MinimaxH3ImageImageEditComponents",
    "MinimaxH3ImageImageEditInputs",
    "MinimaxH3ImageImageEditModel",
    "MinimaxH3ImageImageEditParams",
    "MinimaxH3ImageImageEditResult",
    "MinimaxH3Ref2vaBaseVideoGenerateAudioResult",
    "MinimaxH3Ref2vaBaseVideoGenerateComponents",
    "MinimaxH3Ref2vaBaseVideoGenerateFrameResult",
    "MinimaxH3Ref2vaBaseVideoGenerateFramesResult",
    "MinimaxH3Ref2vaBaseVideoGenerateInputs",
    "MinimaxH3Ref2vaBaseVideoGenerateModel",
    "MinimaxH3Ref2vaBaseVideoGenerateParams",
    "MinimaxH3Ref2vaBaseVideoGenerateResult",
    "MinimaxH3Ref2vaBaseVideoGenerateVideoFramesResult",
    "MinimaxH3Ref2vaVideoGenerateAudioResult",
    "MinimaxH3Ref2vaVideoGenerateComponents",
    "MinimaxH3Ref2vaVideoGenerateFrameResult",
    "MinimaxH3Ref2vaVideoGenerateFramesResult",
    "MinimaxH3Ref2vaVideoGenerateInputs",
    "MinimaxH3Ref2vaVideoGenerateModel",
    "MinimaxH3Ref2vaVideoGenerateParams",
    "MinimaxH3Ref2vaVideoGenerateResult",
    "MinimaxH3Ref2vaVideoGenerateVideoFramesResult",
    "MinimaxH3VideoGenerateAudioResult",
    "MinimaxH3VideoGenerateComponents",
    "MinimaxH3VideoGenerateFrameResult",
    "MinimaxH3VideoGenerateFramesResult",
    "MinimaxH3VideoGenerateInputs",
    "MinimaxH3VideoGenerateModel",
    "MinimaxH3VideoGenerateParams",
    "MinimaxH3VideoGenerateResult",
    "MinimaxH3VideoGenerateVideoFramesResult",
    "MinimaxMusic3AudioGenerateComponents",
    "MinimaxMusic3AudioGenerateInputs",
    "MinimaxMusic3AudioGenerateModel",
    "MinimaxMusic3AudioGenerateParams",
    "MinimaxMusic3AudioGenerateResult",
    "Model",
    "Moge2ImageGeometryComponents",
    "Moge2ImageGeometryInputs",
    "Moge2ImageGeometryModel",
    "Moge2ImageGeometryParams",
    "Moge2ImageGeometryResult",
    "Moge3ImageGeometryComponents",
    "Moge3ImageGeometryInputs",
    "Moge3ImageGeometryModel",
    "Moge3ImageGeometryParams",
    "Moge3ImageGeometryResult",
    "MossImageImageGenerateComponents",
    "MossImageImageGenerateInputs",
    "MossImageImageGenerateModel",
    "MossImageImageGenerateParams",
    "MossImageImageGenerateResult",
    "MossSoundeffectAudioGenerateComponents",
    "MossSoundeffectAudioGenerateInputs",
    "MossSoundeffectAudioGenerateModel",
    "MossSoundeffectAudioGenerateParams",
    "MossSoundeffectAudioGenerateResult",
    "MossTranscribeDiarizeAudioTranscribeComponents",
    "MossTranscribeDiarizeAudioTranscribeInputs",
    "MossTranscribeDiarizeAudioTranscribeModel",
    "MossTranscribeDiarizeAudioTranscribeParams",
    "MossTranscribeDiarizeAudioTranscribeResult",
    "NafnetDeblurImageEnhanceComponents",
    "NafnetDeblurImageEnhanceInputs",
    "NafnetDeblurImageEnhanceModel",
    "NafnetDeblurImageEnhanceParams",
    "NafnetDeblurImageEnhanceResult",
    "NafnetImageEnhanceComponents",
    "NafnetImageEnhanceInputs",
    "NafnetImageEnhanceModel",
    "NafnetImageEnhanceParams",
    "NafnetImageEnhanceResult",
    "PathRef",
    "Point",
    "PosesFormats",
    "Qwen3AsrAudioTranscribeComponents",
    "Qwen3AsrAudioTranscribeInputs",
    "Qwen3AsrAudioTranscribeModel",
    "Qwen3AsrAudioTranscribeParams",
    "Qwen3AsrAudioTranscribeResult",
    "Qwen3TtsAudioSpeechComponents",
    "Qwen3TtsAudioSpeechInputs",
    "Qwen3TtsAudioSpeechModel",
    "Qwen3TtsAudioSpeechParams",
    "Qwen3TtsAudioSpeechResult",
    "Qwen3TtsVoicedesignAudioSpeechComponents",
    "Qwen3TtsVoicedesignAudioSpeechInputs",
    "Qwen3TtsVoicedesignAudioSpeechModel",
    "Qwen3TtsVoicedesignAudioSpeechParams",
    "Qwen3TtsVoicedesignAudioSpeechResult",
    "QwenImage21ImageEditComponents",
    "QwenImage21ImageEditInputs",
    "QwenImage21ImageEditModel",
    "QwenImage21ImageEditParams",
    "QwenImage21ImageEditResult",
    "QwenImage21ImageGenerateComponents",
    "QwenImage21ImageGenerateInputs",
    "QwenImage21ImageGenerateModel",
    "QwenImage21ImageGenerateParams",
    "QwenImage21ImageGenerateResult",
    "RasterFormats",
    "RealCuganImageUpscaleComponents",
    "RealCuganImageUpscaleInputs",
    "RealCuganImageUpscaleModel",
    "RealCuganImageUpscaleParams",
    "RealCuganImageUpscaleResult",
    "RealesrganAnimevideov3ImageUpscaleComponents",
    "RealesrganAnimevideov3ImageUpscaleInputs",
    "RealesrganAnimevideov3ImageUpscaleModel",
    "RealesrganAnimevideov3ImageUpscaleParams",
    "RealesrganAnimevideov3ImageUpscaleResult",
    "RealesrganImageUpscaleComponents",
    "RealesrganImageUpscaleInputs",
    "RealesrganImageUpscaleModel",
    "RealesrganImageUpscaleParams",
    "RealesrganImageUpscaleResult",
    "RelayVsrVideoUpscaleAudioResult",
    "RelayVsrVideoUpscaleComponents",
    "RelayVsrVideoUpscaleFrameResult",
    "RelayVsrVideoUpscaleFramesResult",
    "RelayVsrVideoUpscaleInputs",
    "RelayVsrVideoUpscaleModel",
    "RelayVsrVideoUpscaleParams",
    "RelayVsrVideoUpscaleResult",
    "RelayVsrVideoUpscaleVideoFramesResult",
    "RfDetrImageDetectComponents",
    "RfDetrImageDetectInputs",
    "RfDetrImageDetectModel",
    "RfDetrImageDetectParams",
    "RfDetrImageDetectResult",
    "RfDetrVideoTrackComponents",
    "RfDetrVideoTrackInputs",
    "RfDetrVideoTrackModel",
    "RfDetrVideoTrackParams",
    "RfDetrVideoTrackResult",
    "RifeVideoInterpolateAudioResult",
    "RifeVideoInterpolateComponents",
    "RifeVideoInterpolateFrameResult",
    "RifeVideoInterpolateFramesResult",
    "RifeVideoInterpolateInputs",
    "RifeVideoInterpolateModel",
    "RifeVideoInterpolateParams",
    "RifeVideoInterpolateResult",
    "RifeVideoInterpolateVideoFramesResult",
    "RtmwImagePoseComponents",
    "RtmwImagePoseInputs",
    "RtmwImagePoseModel",
    "RtmwImagePoseParams",
    "RtmwImagePoseResult",
    "Sam21ImageSegmentComponents",
    "Sam21ImageSegmentInputs",
    "Sam21ImageSegmentModel",
    "Sam21ImageSegmentParams",
    "Sam21ImageSegmentResult",
    "Sam21VideoSegmentComponents",
    "Sam21VideoSegmentFrameResult",
    "Sam21VideoSegmentFramesResult",
    "Sam21VideoSegmentInputs",
    "Sam21VideoSegmentModel",
    "Sam21VideoSegmentParams",
    "Sam21VideoSegmentResult",
    "Sam21VideoSegmentVideoFramesResult",
    "Sam31ImageSegmentComponents",
    "Sam31ImageSegmentInputs",
    "Sam31ImageSegmentModel",
    "Sam31ImageSegmentParams",
    "Sam31ImageSegmentResult",
    "Sam31VideoSegmentComponents",
    "Sam31VideoSegmentFrameResult",
    "Sam31VideoSegmentFramesResult",
    "Sam31VideoSegmentInputs",
    "Sam31VideoSegmentModel",
    "Sam31VideoSegmentParams",
    "Sam31VideoSegmentResult",
    "Sam31VideoSegmentVideoFramesResult",
    "Sam3ImageSegmentComponents",
    "Sam3ImageSegmentInputs",
    "Sam3ImageSegmentModel",
    "Sam3ImageSegmentParams",
    "Sam3ImageSegmentResult",
    "SamImageSegmentComponents",
    "SamImageSegmentInputs",
    "SamImageSegmentModel",
    "SamImageSegmentParams",
    "SamImageSegmentResult",
    "Seedvr2VideoUpscaleAudioResult",
    "Seedvr2VideoUpscaleComponents",
    "Seedvr2VideoUpscaleFrameResult",
    "Seedvr2VideoUpscaleFramesResult",
    "Seedvr2VideoUpscaleInputs",
    "Seedvr2VideoUpscaleModel",
    "Seedvr2VideoUpscaleParams",
    "Seedvr2VideoUpscaleResult",
    "Seedvr2VideoUpscaleVideoFramesResult",
    "ShotsFormats",
    "SidonAudioEnhanceComponents",
    "SidonAudioEnhanceInputs",
    "SidonAudioEnhanceModel",
    "SidonAudioEnhanceParams",
    "SidonAudioEnhanceResult",
    "Siglip2ImageEmbedComponents",
    "Siglip2ImageEmbedInputs",
    "Siglip2ImageEmbedModel",
    "Siglip2ImageEmbedParams",
    "Siglip2ImageEmbedResult",
    "Siglip2TextEmbedComponents",
    "Siglip2TextEmbedInputs",
    "Siglip2TextEmbedModel",
    "Siglip2TextEmbedParams",
    "Siglip2TextEmbedResult",
    "StableAudioAudioGenerateComponents",
    "StableAudioAudioGenerateInputs",
    "StableAudioAudioGenerateModel",
    "StableAudioAudioGenerateParams",
    "StableAudioAudioGenerateResult",
    "Take",
    "TracksFormats",
    "TrajectoriesFormats",
    "TranscriptFormats",
    "Transnet2VideoShotsComponents",
    "Transnet2VideoShotsInputs",
    "Transnet2VideoShotsModel",
    "Transnet2VideoShotsParams",
    "Transnet2VideoShotsResult",
    "UploadRef",
    "VideoAndFramesFormats",
    "VideoAudioFormats",
    "VideoDepthAnythingMetricVideoGeometryComponents",
    "VideoDepthAnythingMetricVideoGeometryFrameResult",
    "VideoDepthAnythingMetricVideoGeometryFramesResult",
    "VideoDepthAnythingMetricVideoGeometryInputs",
    "VideoDepthAnythingMetricVideoGeometryModel",
    "VideoDepthAnythingMetricVideoGeometryParams",
    "VideoDepthAnythingMetricVideoGeometryRasterResult",
    "VideoDepthAnythingMetricVideoGeometryResult",
    "VideoDepthAnythingMetricVideoGeometryVideoFramesResult",
    "VideoDepthAnythingVideoGeometryComponents",
    "VideoDepthAnythingVideoGeometryFrameResult",
    "VideoDepthAnythingVideoGeometryFramesResult",
    "VideoDepthAnythingVideoGeometryInputs",
    "VideoDepthAnythingVideoGeometryModel",
    "VideoDepthAnythingVideoGeometryParams",
    "VideoDepthAnythingVideoGeometryRasterResult",
    "VideoDepthAnythingVideoGeometryResult",
    "VideoDepthAnythingVideoGeometryVideoFramesResult",
    "VideoFormats",
    "VideoFrameFormats",
    "VideoFrames",
    "VideoFramesFormats",
    "VideoInput",
    "VideoRasterFormats",
    "VideomaeVideoClassifyComponents",
    "VideomaeVideoClassifyInputs",
    "VideomaeVideoClassifyModel",
    "VideomaeVideoClassifyParams",
    "VideomaeVideoClassifyResult",
    "VideoprismTextEmbedComponents",
    "VideoprismTextEmbedInputs",
    "VideoprismTextEmbedModel",
    "VideoprismTextEmbedParams",
    "VideoprismTextEmbedResult",
    "VideoprismVideoEmbedComponents",
    "VideoprismVideoEmbedInputs",
    "VideoprismVideoEmbedModel",
    "VideoprismVideoEmbedParams",
    "VideoprismVideoEmbedResult",
    "VitmatteImageMatteComponents",
    "VitmatteImageMatteInputs",
    "VitmatteImageMatteModel",
    "VitmatteImageMatteParams",
    "VitmatteImageMatteResult",
    "VoiceIsolatorAudioEnhanceComponents",
    "VoiceIsolatorAudioEnhanceInputs",
    "VoiceIsolatorAudioEnhanceModel",
    "VoiceIsolatorAudioEnhanceParams",
    "VoiceIsolatorAudioEnhanceResult",
    "VoiceReference",
    "Voxcpm2AudioSpeechComponents",
    "Voxcpm2AudioSpeechInputs",
    "Voxcpm2AudioSpeechModel",
    "Voxcpm2AudioSpeechParams",
    "Voxcpm2AudioSpeechResult",
    "Yue2AudioGenerateComponents",
    "Yue2AudioGenerateInputs",
    "Yue2AudioGenerateModel",
    "Yue2AudioGenerateParams",
    "Yue2AudioGenerateResult",
    "YunetImageDetectFaceComponents",
    "YunetImageDetectFaceInputs",
    "YunetImageDetectFaceModel",
    "YunetImageDetectFaceParams",
    "YunetImageDetectFaceResult",
    "ZImageImageGenerateComponents",
    "ZImageImageGenerateInputs",
    "ZImageImageGenerateModel",
    "ZImageImageGenerateParams",
    "ZImageImageGenerateResult",
    "Zonos2AudioSpeechComponents",
    "Zonos2AudioSpeechInputs",
    "Zonos2AudioSpeechModel",
    "Zonos2AudioSpeechParams",
    "Zonos2AudioSpeechResult",
    "Zonos3AudioSpeechComponents",
    "Zonos3AudioSpeechInputs",
    "Zonos3AudioSpeechModel",
    "Zonos3AudioSpeechParams",
    "Zonos3AudioSpeechResult",
]


class AsyncKinds:
    @overload
    async def run(self, kind: Literal["ace_step/audio.generate"], *, inputs: AceStepAudioGenerateInputs, params: AceStepAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: AceStepAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> AceStepAudioGenerateResult: ...

    @overload
    async def run(self, kind: Literal["anima/image.generate"], *, inputs: AnimaImageGenerateInputs, params: AnimaImageGenerateParams | None = None, formats: ImageFormats | None = None, components: AnimaImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> AnimaImageGenerateResult: ...

    @overload
    async def run(self, kind: Literal["anyline/image.lineart"], *, inputs: AnylineImageLineartInputs, params: AnylineImageLineartParams | None = None, formats: ImageFormats | None = None, components: AnylineImageLineartComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> AnylineImageLineartResult: ...

    @overload
    async def run(self, kind: Literal["beat_this/audio.beats"], *, inputs: BeatThisAudioBeatsInputs, params: BeatThisAudioBeatsParams | None = None, formats: BeatsFormats | None = None, components: BeatThisAudioBeatsComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> BeatThisAudioBeatsResult: ...

    @overload
    async def run(self, kind: Literal["ben2/image.matte"], *, inputs: Ben2ImageMatteInputs, params: Ben2ImageMatteParams | None = None, formats: ImageFormats | None = None, components: Ben2ImageMatteComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ben2ImageMatteResult: ...

    @overload
    async def run(self, kind: Literal["birefnet/image.matte"], *, inputs: BirefnetImageMatteInputs, params: BirefnetImageMatteParams | None = None, formats: ImageFormats | None = None, components: BirefnetImageMatteComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> BirefnetImageMatteResult: ...

    @overload
    async def run(self, kind: Literal["birefnet:matting/image.matte"], *, inputs: BirefnetMattingImageMatteInputs, params: BirefnetMattingImageMatteParams | None = None, formats: ImageFormats | None = None, components: BirefnetMattingImageMatteComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> BirefnetMattingImageMatteResult: ...

    @overload
    async def run(self, kind: Literal["bs_roformer/audio.separate"], *, inputs: BsRoformerAudioSeparateInputs, params: BsRoformerAudioSeparateParams | None = None, formats: AudioFormats | None = None, components: BsRoformerAudioSeparateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> BsRoformerAudioSeparateResult: ...

    @overload
    async def run(self, kind: Literal["cohere_asr2/audio.transcribe"], *, inputs: CohereAsr2AudioTranscribeInputs, params: CohereAsr2AudioTranscribeParams | None = None, formats: TranscriptFormats | None = None, components: CohereAsr2AudioTranscribeComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> CohereAsr2AudioTranscribeResult: ...

    @overload
    async def run(self, kind: Literal["cotracker3/video.track_points"], *, inputs: Cotracker3VideoTrackPointsInputs, params: Cotracker3VideoTrackPointsParams | None = None, formats: TrajectoriesFormats | None = None, components: Cotracker3VideoTrackPointsComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Cotracker3VideoTrackPointsResult: ...

    @overload
    async def run(self, kind: Literal["ddcolor/image.colorize"], *, inputs: DdcolorImageColorizeInputs, params: DdcolorImageColorizeParams | None = None, formats: ImageFormats | None = None, components: DdcolorImageColorizeComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> DdcolorImageColorizeResult: ...

    @overload
    async def run(self, kind: Literal["depth_anything3/image.geometry"], *, inputs: DepthAnything3ImageGeometryInputs, params: DepthAnything3ImageGeometryParams | None = None, formats: RasterFormats | None = None, components: DepthAnything3ImageGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> DepthAnything3ImageGeometryResult: ...

    @overload
    async def run(self, kind: Literal["depth_anything3:video/video.reconstruct"], *, inputs: DepthAnything3VideoVideoReconstructInputs, params: DepthAnything3VideoVideoReconstructParams | None = None, formats: RasterFormats | None = None, components: DepthAnything3VideoVideoReconstructComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> DepthAnything3VideoVideoReconstructResult: ...

    @overload
    async def run(self, kind: Literal["dinov2/image.embed"], *, inputs: Dinov2ImageEmbedInputs, params: Dinov2ImageEmbedParams | None = None, formats: EmbeddingFormats | None = None, components: Dinov2ImageEmbedComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Dinov2ImageEmbedResult: ...

    @overload
    async def run(self, kind: Literal["dwpose/image.pose"], *, inputs: DwposeImagePoseInputs, params: DwposeImagePoseParams | None = None, formats: PosesFormats | None = None, components: DwposeImagePoseComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> DwposeImagePoseResult: ...

    @overload
    async def run(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoAndFramesFormats, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> FgtVideoInpaintVideoFramesResult: ...

    @overload
    async def run(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoFramesFormats, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> FgtVideoInpaintFramesResult: ...

    @overload
    async def run(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoFrameFormats, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> FgtVideoInpaintFrameResult: ...

    @overload
    async def run(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoAudioFormats, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> FgtVideoInpaintAudioResult: ...

    @overload
    async def run(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoFormats | None = None, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> FgtVideoInpaintResult: ...

    @overload
    async def run(self, kind: Literal["fgt/video.inpaint"], *, inputs: FgtVideoInpaintInputs, params: FgtVideoInpaintParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: FgtVideoInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> FgtVideoInpaintResult | FgtVideoInpaintVideoFramesResult | FgtVideoInpaintFramesResult | FgtVideoInpaintFrameResult | FgtVideoInpaintAudioResult: ...

    @overload
    async def run(self, kind: Literal["fibo2/image.edit"], *, inputs: Fibo2ImageEditInputs, params: Fibo2ImageEditParams | None = None, formats: ImageFormats | None = None, components: Fibo2ImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Fibo2ImageEditResult: ...

    @overload
    async def run(self, kind: Literal["fibo2/image.generate"], *, inputs: Fibo2ImageGenerateInputs, params: Fibo2ImageGenerateParams | None = None, formats: ImageFormats | None = None, components: Fibo2ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Fibo2ImageGenerateResult: ...

    @overload
    async def run(self, kind: Literal["fish_drama3/audio.speech"], *, inputs: FishDrama3AudioSpeechInputs, params: FishDrama3AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: FishDrama3AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> FishDrama3AudioSpeechResult: ...

    @overload
    async def run(self, kind: Literal["flux3/image.edit"], *, inputs: Flux3ImageEditInputs, params: Flux3ImageEditParams | None = None, formats: ImageFormats | None = None, components: Flux3ImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Flux3ImageEditResult: ...

    @overload
    async def run(self, kind: Literal["flux3/image.generate"], *, inputs: Flux3ImageGenerateInputs, params: Flux3ImageGenerateParams | None = None, formats: ImageFormats | None = None, components: Flux3ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Flux3ImageGenerateResult: ...

    @overload
    async def run(self, kind: Literal["git/image.caption"], *, inputs: GitImageCaptionInputs, params: GitImageCaptionParams | None = None, formats: CaptionFormats | None = None, components: GitImageCaptionComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> GitImageCaptionResult: ...

    @overload
    async def run(self, kind: Literal["git:vatex/video.caption"], *, inputs: GitVatexVideoCaptionInputs, params: GitVatexVideoCaptionParams | None = None, formats: CaptionFormats | None = None, components: GitVatexVideoCaptionComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> GitVatexVideoCaptionResult: ...

    @overload
    async def run(self, kind: Literal["htdemucs/audio.separate"], *, inputs: HtdemucsAudioSeparateInputs, params: HtdemucsAudioSeparateParams | None = None, formats: AudioFormats | None = None, components: HtdemucsAudioSeparateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> HtdemucsAudioSeparateResult: ...

    @overload
    async def run(self, kind: Literal["ideogram4/image.generate"], *, inputs: Ideogram4ImageGenerateInputs, params: Ideogram4ImageGenerateParams | None = None, formats: ImageFormats | None = None, components: Ideogram4ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ideogram4ImageGenerateResult: ...

    @overload
    async def run(self, kind: Literal["irodori_tts/audio.speech"], *, inputs: IrodoriTtsAudioSpeechInputs, params: IrodoriTtsAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: IrodoriTtsAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> IrodoriTtsAudioSpeechResult: ...

    @overload
    async def run(self, kind: Literal["kandinsky_imagesr/image.upscale"], *, inputs: KandinskyImagesrImageUpscaleInputs, params: KandinskyImagesrImageUpscaleParams | None = None, formats: ImageFormats | None = None, components: KandinskyImagesrImageUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> KandinskyImagesrImageUpscaleResult: ...

    @overload
    async def run(self, kind: Literal["krea2/image.generate"], *, inputs: Krea2ImageGenerateInputs, params: Krea2ImageGenerateParams | None = None, formats: ImageFormats | None = None, components: Krea2ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Krea2ImageGenerateResult: ...

    @overload
    async def run(self, kind: Literal["lama/image.inpaint"], *, inputs: LamaImageInpaintInputs, params: LamaImageInpaintParams | None = None, formats: ImageFormats | None = None, components: LamaImageInpaintComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> LamaImageInpaintResult: ...

    @overload
    async def run(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateVideoFramesResult: ...

    @overload
    async def run(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFramesFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateFramesResult: ...

    @overload
    async def run(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFrameFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateFrameResult: ...

    @overload
    async def run(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoAudioFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateAudioResult: ...

    @overload
    async def run(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFormats | None = None, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateResult: ...

    @overload
    async def run(self, kind: Literal["ltx2/video.generate"], *, inputs: Ltx2VideoGenerateInputs, params: Ltx2VideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: Ltx2VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2VideoGenerateResult | Ltx2VideoGenerateVideoFramesResult | Ltx2VideoGenerateFramesResult | Ltx2VideoGenerateFrameResult | Ltx2VideoGenerateAudioResult: ...

    @overload
    async def run(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2BaseVideoGenerateVideoFramesResult: ...

    @overload
    async def run(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoFramesFormats, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2BaseVideoGenerateFramesResult: ...

    @overload
    async def run(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoFrameFormats, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2BaseVideoGenerateFrameResult: ...

    @overload
    async def run(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoAudioFormats, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2BaseVideoGenerateAudioResult: ...

    @overload
    async def run(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2BaseVideoGenerateResult: ...

    @overload
    async def run(self, kind: Literal["ltx2:base/video.generate"], *, inputs: Ltx2BaseVideoGenerateInputs, params: Ltx2BaseVideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: Ltx2BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Ltx2BaseVideoGenerateResult | Ltx2BaseVideoGenerateVideoFramesResult | Ltx2BaseVideoGenerateFramesResult | Ltx2BaseVideoGenerateFrameResult | Ltx2BaseVideoGenerateAudioResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3VideoGenerateVideoFramesResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoFramesFormats, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3VideoGenerateFramesResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3VideoGenerateFrameResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoAudioFormats, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3VideoGenerateAudioResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3VideoGenerateResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3/video.generate"], *, inputs: MinimaxH3VideoGenerateInputs, params: MinimaxH3VideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: MinimaxH3VideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3VideoGenerateResult | MinimaxH3VideoGenerateVideoFramesResult | MinimaxH3VideoGenerateFramesResult | MinimaxH3VideoGenerateFrameResult | MinimaxH3VideoGenerateAudioResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3BaseVideoGenerateVideoFramesResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoFramesFormats, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3BaseVideoGenerateFramesResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3BaseVideoGenerateFrameResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoAudioFormats, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3BaseVideoGenerateAudioResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3BaseVideoGenerateResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:base/video.generate"], *, inputs: MinimaxH3BaseVideoGenerateInputs, params: MinimaxH3BaseVideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: MinimaxH3BaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3BaseVideoGenerateResult | MinimaxH3BaseVideoGenerateVideoFramesResult | MinimaxH3BaseVideoGenerateFramesResult | MinimaxH3BaseVideoGenerateFrameResult | MinimaxH3BaseVideoGenerateAudioResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateVideoFramesResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFramesFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateFramesResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateFrameResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoAudioFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateAudioResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, inputs: MinimaxH3Ref2vaVideoGenerateInputs, params: MinimaxH3Ref2vaVideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaVideoGenerateResult | MinimaxH3Ref2vaVideoGenerateVideoFramesResult | MinimaxH3Ref2vaVideoGenerateFramesResult | MinimaxH3Ref2vaVideoGenerateFrameResult | MinimaxH3Ref2vaVideoGenerateAudioResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoAndFramesFormats, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaBaseVideoGenerateVideoFramesResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoFramesFormats, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaBaseVideoGenerateFramesResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoFrameFormats, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaBaseVideoGenerateFrameResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoAudioFormats, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaBaseVideoGenerateAudioResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoFormats | None = None, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaBaseVideoGenerateResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs, params: MinimaxH3Ref2vaBaseVideoGenerateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3Ref2vaBaseVideoGenerateResult | MinimaxH3Ref2vaBaseVideoGenerateVideoFramesResult | MinimaxH3Ref2vaBaseVideoGenerateFramesResult | MinimaxH3Ref2vaBaseVideoGenerateFrameResult | MinimaxH3Ref2vaBaseVideoGenerateAudioResult: ...

    @overload
    async def run(self, kind: Literal["minimax_h3_image/image.edit"], *, inputs: MinimaxH3ImageImageEditInputs, params: MinimaxH3ImageImageEditParams | None = None, formats: ImageFormats | None = None, components: MinimaxH3ImageImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxH3ImageImageEditResult: ...

    @overload
    async def run(self, kind: Literal["minimax_music3/audio.generate"], *, inputs: MinimaxMusic3AudioGenerateInputs, params: MinimaxMusic3AudioGenerateParams | None = None, formats: AudioFormats | None = None, components: MinimaxMusic3AudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MinimaxMusic3AudioGenerateResult: ...

    @overload
    async def run(self, kind: Literal["moge2/image.geometry"], *, inputs: Moge2ImageGeometryInputs, params: Moge2ImageGeometryParams | None = None, formats: RasterFormats | None = None, components: Moge2ImageGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Moge2ImageGeometryResult: ...

    @overload
    async def run(self, kind: Literal["moge3/image.geometry"], *, inputs: Moge3ImageGeometryInputs, params: Moge3ImageGeometryParams | None = None, formats: RasterFormats | None = None, components: Moge3ImageGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Moge3ImageGeometryResult: ...

    @overload
    async def run(self, kind: Literal["moss_image/image.generate"], *, inputs: MossImageImageGenerateInputs, params: MossImageImageGenerateParams | None = None, formats: ImageFormats | None = None, components: MossImageImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MossImageImageGenerateResult: ...

    @overload
    async def run(self, kind: Literal["moss_soundeffect/audio.generate"], *, inputs: MossSoundeffectAudioGenerateInputs, params: MossSoundeffectAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: MossSoundeffectAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MossSoundeffectAudioGenerateResult: ...

    @overload
    async def run(self, kind: Literal["moss_transcribe_diarize/audio.transcribe"], *, inputs: MossTranscribeDiarizeAudioTranscribeInputs, params: MossTranscribeDiarizeAudioTranscribeParams | None = None, formats: TranscriptFormats | None = None, components: MossTranscribeDiarizeAudioTranscribeComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> MossTranscribeDiarizeAudioTranscribeResult: ...

    @overload
    async def run(self, kind: Literal["nafnet/image.enhance"], *, inputs: NafnetImageEnhanceInputs, params: NafnetImageEnhanceParams | None = None, formats: ImageFormats | None = None, components: NafnetImageEnhanceComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> NafnetImageEnhanceResult: ...

    @overload
    async def run(self, kind: Literal["nafnet:deblur/image.enhance"], *, inputs: NafnetDeblurImageEnhanceInputs, params: NafnetDeblurImageEnhanceParams | None = None, formats: ImageFormats | None = None, components: NafnetDeblurImageEnhanceComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> NafnetDeblurImageEnhanceResult: ...

    @overload
    async def run(self, kind: Literal["qwen3_asr/audio.transcribe"], *, inputs: Qwen3AsrAudioTranscribeInputs, params: Qwen3AsrAudioTranscribeParams | None = None, formats: TranscriptFormats | None = None, components: Qwen3AsrAudioTranscribeComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Qwen3AsrAudioTranscribeResult: ...

    @overload
    async def run(self, kind: Literal["qwen3_tts/audio.speech"], *, inputs: Qwen3TtsAudioSpeechInputs, params: Qwen3TtsAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Qwen3TtsAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Qwen3TtsAudioSpeechResult: ...

    @overload
    async def run(self, kind: Literal["qwen3_tts:voicedesign/audio.speech"], *, inputs: Qwen3TtsVoicedesignAudioSpeechInputs, params: Qwen3TtsVoicedesignAudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Qwen3TtsVoicedesignAudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Qwen3TtsVoicedesignAudioSpeechResult: ...

    @overload
    async def run(self, kind: Literal["qwen_image2_1/image.edit"], *, inputs: QwenImage21ImageEditInputs, params: QwenImage21ImageEditParams | None = None, formats: ImageFormats | None = None, components: QwenImage21ImageEditComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> QwenImage21ImageEditResult: ...

    @overload
    async def run(self, kind: Literal["qwen_image2_1/image.generate"], *, inputs: QwenImage21ImageGenerateInputs, params: QwenImage21ImageGenerateParams | None = None, formats: ImageFormats | None = None, components: QwenImage21ImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> QwenImage21ImageGenerateResult: ...

    @overload
    async def run(self, kind: Literal["real_cugan/image.upscale"], *, inputs: RealCuganImageUpscaleInputs, params: RealCuganImageUpscaleParams | None = None, formats: ImageFormats | None = None, components: RealCuganImageUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RealCuganImageUpscaleResult: ...

    @overload
    async def run(self, kind: Literal["realesrgan/image.upscale"], *, inputs: RealesrganImageUpscaleInputs, params: RealesrganImageUpscaleParams | None = None, formats: ImageFormats | None = None, components: RealesrganImageUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RealesrganImageUpscaleResult: ...

    @overload
    async def run(self, kind: Literal["realesrgan:animevideov3/image.upscale"], *, inputs: RealesrganAnimevideov3ImageUpscaleInputs, params: RealesrganAnimevideov3ImageUpscaleParams | None = None, formats: ImageFormats | None = None, components: RealesrganAnimevideov3ImageUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RealesrganAnimevideov3ImageUpscaleResult: ...

    @overload
    async def run(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoAndFramesFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleVideoFramesResult: ...

    @overload
    async def run(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFramesFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleFramesResult: ...

    @overload
    async def run(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFrameFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleFrameResult: ...

    @overload
    async def run(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoAudioFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleAudioResult: ...

    @overload
    async def run(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFormats | None = None, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleResult: ...

    @overload
    async def run(self, kind: Literal["relay_vsr/video.upscale"], *, inputs: RelayVsrVideoUpscaleInputs, params: RelayVsrVideoUpscaleParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: RelayVsrVideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RelayVsrVideoUpscaleResult | RelayVsrVideoUpscaleVideoFramesResult | RelayVsrVideoUpscaleFramesResult | RelayVsrVideoUpscaleFrameResult | RelayVsrVideoUpscaleAudioResult: ...

    @overload
    async def run(self, kind: Literal["rf_detr/image.detect"], *, inputs: RfDetrImageDetectInputs, params: RfDetrImageDetectParams | None = None, formats: DetectionsFormats | None = None, components: RfDetrImageDetectComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RfDetrImageDetectResult: ...

    @overload
    async def run(self, kind: Literal["rf_detr/video.track"], *, inputs: RfDetrVideoTrackInputs, params: RfDetrVideoTrackParams | None = None, formats: TracksFormats | None = None, components: RfDetrVideoTrackComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RfDetrVideoTrackResult: ...

    @overload
    async def run(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoAndFramesFormats, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RifeVideoInterpolateVideoFramesResult: ...

    @overload
    async def run(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoFramesFormats, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RifeVideoInterpolateFramesResult: ...

    @overload
    async def run(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoFrameFormats, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RifeVideoInterpolateFrameResult: ...

    @overload
    async def run(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoAudioFormats, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RifeVideoInterpolateAudioResult: ...

    @overload
    async def run(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoFormats | None = None, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RifeVideoInterpolateResult: ...

    @overload
    async def run(self, kind: Literal["rife/video.interpolate"], *, inputs: RifeVideoInterpolateInputs, params: RifeVideoInterpolateParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: RifeVideoInterpolateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RifeVideoInterpolateResult | RifeVideoInterpolateVideoFramesResult | RifeVideoInterpolateFramesResult | RifeVideoInterpolateFrameResult | RifeVideoInterpolateAudioResult: ...

    @overload
    async def run(self, kind: Literal["rtmw/image.pose"], *, inputs: RtmwImagePoseInputs, params: RtmwImagePoseParams | None = None, formats: PosesFormats | None = None, components: RtmwImagePoseComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> RtmwImagePoseResult: ...

    @overload
    async def run(self, kind: Literal["sam/image.segment"], *, inputs: SamImageSegmentInputs, params: SamImageSegmentParams | None = None, formats: ImageFormats | None = None, components: SamImageSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> SamImageSegmentResult: ...

    @overload
    async def run(self, kind: Literal["sam2_1/image.segment"], *, inputs: Sam21ImageSegmentInputs, params: Sam21ImageSegmentParams | None = None, formats: ImageFormats | None = None, components: Sam21ImageSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam21ImageSegmentResult: ...

    @overload
    async def run(self, kind: Literal["sam2_1/video.segment"], *, inputs: Sam21VideoSegmentInputs, params: Sam21VideoSegmentParams | None = None, formats: VideoAndFramesFormats, components: Sam21VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam21VideoSegmentVideoFramesResult: ...

    @overload
    async def run(self, kind: Literal["sam2_1/video.segment"], *, inputs: Sam21VideoSegmentInputs, params: Sam21VideoSegmentParams | None = None, formats: VideoFramesFormats, components: Sam21VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam21VideoSegmentFramesResult: ...

    @overload
    async def run(self, kind: Literal["sam2_1/video.segment"], *, inputs: Sam21VideoSegmentInputs, params: Sam21VideoSegmentParams | None = None, formats: VideoFrameFormats, components: Sam21VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam21VideoSegmentFrameResult: ...

    @overload
    async def run(self, kind: Literal["sam2_1/video.segment"], *, inputs: Sam21VideoSegmentInputs, params: Sam21VideoSegmentParams | None = None, formats: VideoFormats | None = None, components: Sam21VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam21VideoSegmentResult: ...

    @overload
    async def run(self, kind: Literal["sam2_1/video.segment"], *, inputs: Sam21VideoSegmentInputs, params: Sam21VideoSegmentParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats, components: Sam21VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam21VideoSegmentResult | Sam21VideoSegmentVideoFramesResult | Sam21VideoSegmentFramesResult | Sam21VideoSegmentFrameResult: ...

    @overload
    async def run(self, kind: Literal["sam3/image.segment"], *, inputs: Sam3ImageSegmentInputs, params: Sam3ImageSegmentParams | None = None, formats: DetectionsFormats | None = None, components: Sam3ImageSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam3ImageSegmentResult: ...

    @overload
    async def run(self, kind: Literal["sam3_1/image.segment"], *, inputs: Sam31ImageSegmentInputs, params: Sam31ImageSegmentParams | None = None, formats: DetectionsFormats | None = None, components: Sam31ImageSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam31ImageSegmentResult: ...

    @overload
    async def run(self, kind: Literal["sam3_1/video.segment"], *, inputs: Sam31VideoSegmentInputs, params: Sam31VideoSegmentParams | None = None, formats: VideoAndFramesFormats, components: Sam31VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam31VideoSegmentVideoFramesResult: ...

    @overload
    async def run(self, kind: Literal["sam3_1/video.segment"], *, inputs: Sam31VideoSegmentInputs, params: Sam31VideoSegmentParams | None = None, formats: VideoFramesFormats, components: Sam31VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam31VideoSegmentFramesResult: ...

    @overload
    async def run(self, kind: Literal["sam3_1/video.segment"], *, inputs: Sam31VideoSegmentInputs, params: Sam31VideoSegmentParams | None = None, formats: VideoFrameFormats, components: Sam31VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam31VideoSegmentFrameResult: ...

    @overload
    async def run(self, kind: Literal["sam3_1/video.segment"], *, inputs: Sam31VideoSegmentInputs, params: Sam31VideoSegmentParams | None = None, formats: VideoFormats | None = None, components: Sam31VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam31VideoSegmentResult: ...

    @overload
    async def run(self, kind: Literal["sam3_1/video.segment"], *, inputs: Sam31VideoSegmentInputs, params: Sam31VideoSegmentParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats, components: Sam31VideoSegmentComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Sam31VideoSegmentResult | Sam31VideoSegmentVideoFramesResult | Sam31VideoSegmentFramesResult | Sam31VideoSegmentFrameResult: ...

    @overload
    async def run(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoAndFramesFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleVideoFramesResult: ...

    @overload
    async def run(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFramesFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleFramesResult: ...

    @overload
    async def run(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFrameFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleFrameResult: ...

    @overload
    async def run(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoAudioFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleAudioResult: ...

    @overload
    async def run(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFormats | None = None, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleResult: ...

    @overload
    async def run(self, kind: Literal["seedvr2/video.upscale"], *, inputs: Seedvr2VideoUpscaleInputs, params: Seedvr2VideoUpscaleParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoAudioFormats, components: Seedvr2VideoUpscaleComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Seedvr2VideoUpscaleResult | Seedvr2VideoUpscaleVideoFramesResult | Seedvr2VideoUpscaleFramesResult | Seedvr2VideoUpscaleFrameResult | Seedvr2VideoUpscaleAudioResult: ...

    @overload
    async def run(self, kind: Literal["sidon/audio.enhance"], *, inputs: SidonAudioEnhanceInputs, params: SidonAudioEnhanceParams | None = None, formats: AudioFormats | None = None, components: SidonAudioEnhanceComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> SidonAudioEnhanceResult: ...

    @overload
    async def run(self, kind: Literal["siglip2/image.embed"], *, inputs: Siglip2ImageEmbedInputs, params: Siglip2ImageEmbedParams | None = None, formats: EmbeddingFormats | None = None, components: Siglip2ImageEmbedComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Siglip2ImageEmbedResult: ...

    @overload
    async def run(self, kind: Literal["siglip2/text.embed"], *, inputs: Siglip2TextEmbedInputs, params: Siglip2TextEmbedParams | None = None, formats: EmbeddingFormats | None = None, components: Siglip2TextEmbedComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Siglip2TextEmbedResult: ...

    @overload
    async def run(self, kind: Literal["stable_audio/audio.generate"], *, inputs: StableAudioAudioGenerateInputs, params: StableAudioAudioGenerateParams | None = None, formats: AudioFormats | None = None, components: StableAudioAudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> StableAudioAudioGenerateResult: ...

    @overload
    async def run(self, kind: Literal["transnet2/video.shots"], *, inputs: Transnet2VideoShotsInputs, params: Transnet2VideoShotsParams | None = None, formats: ShotsFormats | None = None, components: Transnet2VideoShotsComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Transnet2VideoShotsResult: ...

    @overload
    async def run(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoAndFramesFormats, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingVideoGeometryVideoFramesResult: ...

    @overload
    async def run(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoFramesFormats, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingVideoGeometryFramesResult: ...

    @overload
    async def run(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoFrameFormats, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingVideoGeometryFrameResult: ...

    @overload
    async def run(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoRasterFormats, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingVideoGeometryRasterResult: ...

    @overload
    async def run(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoFormats | None = None, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingVideoGeometryResult: ...

    @overload
    async def run(self, kind: Literal["video_depth_anything/video.geometry"], *, inputs: VideoDepthAnythingVideoGeometryInputs, params: VideoDepthAnythingVideoGeometryParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoRasterFormats, components: VideoDepthAnythingVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingVideoGeometryResult | VideoDepthAnythingVideoGeometryVideoFramesResult | VideoDepthAnythingVideoGeometryFramesResult | VideoDepthAnythingVideoGeometryFrameResult | VideoDepthAnythingVideoGeometryRasterResult: ...

    @overload
    async def run(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoAndFramesFormats, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingMetricVideoGeometryVideoFramesResult: ...

    @overload
    async def run(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoFramesFormats, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingMetricVideoGeometryFramesResult: ...

    @overload
    async def run(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoFrameFormats, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingMetricVideoGeometryFrameResult: ...

    @overload
    async def run(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoRasterFormats, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingMetricVideoGeometryRasterResult: ...

    @overload
    async def run(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoFormats | None = None, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingMetricVideoGeometryResult: ...

    @overload
    async def run(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, inputs: VideoDepthAnythingMetricVideoGeometryInputs, params: VideoDepthAnythingMetricVideoGeometryParams | None = None, formats: VideoFormats | VideoAndFramesFormats | VideoFramesFormats | VideoFrameFormats | VideoRasterFormats, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoDepthAnythingMetricVideoGeometryResult | VideoDepthAnythingMetricVideoGeometryVideoFramesResult | VideoDepthAnythingMetricVideoGeometryFramesResult | VideoDepthAnythingMetricVideoGeometryFrameResult | VideoDepthAnythingMetricVideoGeometryRasterResult: ...

    @overload
    async def run(self, kind: Literal["videomae/video.classify"], *, inputs: VideomaeVideoClassifyInputs, params: VideomaeVideoClassifyParams | None = None, formats: ClassesFormats | None = None, components: VideomaeVideoClassifyComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideomaeVideoClassifyResult: ...

    @overload
    async def run(self, kind: Literal["videoprism/text.embed"], *, inputs: VideoprismTextEmbedInputs, params: VideoprismTextEmbedParams | None = None, formats: EmbeddingFormats | None = None, components: VideoprismTextEmbedComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoprismTextEmbedResult: ...

    @overload
    async def run(self, kind: Literal["videoprism/video.embed"], *, inputs: VideoprismVideoEmbedInputs, params: VideoprismVideoEmbedParams | None = None, formats: EmbeddingFormats | None = None, components: VideoprismVideoEmbedComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VideoprismVideoEmbedResult: ...

    @overload
    async def run(self, kind: Literal["vitmatte/image.matte"], *, inputs: VitmatteImageMatteInputs, params: VitmatteImageMatteParams | None = None, formats: ImageFormats | None = None, components: VitmatteImageMatteComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VitmatteImageMatteResult: ...

    @overload
    async def run(self, kind: Literal["voice_isolator/audio.enhance"], *, inputs: VoiceIsolatorAudioEnhanceInputs, params: VoiceIsolatorAudioEnhanceParams | None = None, formats: AudioFormats | None = None, components: VoiceIsolatorAudioEnhanceComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> VoiceIsolatorAudioEnhanceResult: ...

    @overload
    async def run(self, kind: Literal["voxcpm2/audio.speech"], *, inputs: Voxcpm2AudioSpeechInputs, params: Voxcpm2AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Voxcpm2AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Voxcpm2AudioSpeechResult: ...

    @overload
    async def run(self, kind: Literal["yue2/audio.generate"], *, inputs: Yue2AudioGenerateInputs, params: Yue2AudioGenerateParams | None = None, formats: AudioFormats | None = None, components: Yue2AudioGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Yue2AudioGenerateResult: ...

    @overload
    async def run(self, kind: Literal["yunet/image.detect_face"], *, inputs: YunetImageDetectFaceInputs, params: YunetImageDetectFaceParams | None = None, formats: FacesFormats | None = None, components: YunetImageDetectFaceComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> YunetImageDetectFaceResult: ...

    @overload
    async def run(self, kind: Literal["z_image/image.generate"], *, inputs: ZImageImageGenerateInputs, params: ZImageImageGenerateParams | None = None, formats: ImageFormats | None = None, components: ZImageImageGenerateComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> ZImageImageGenerateResult: ...

    @overload
    async def run(self, kind: Literal["zonos2/audio.speech"], *, inputs: Zonos2AudioSpeechInputs, params: Zonos2AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Zonos2AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Zonos2AudioSpeechResult: ...

    @overload
    async def run(self, kind: Literal["zonos3/audio.speech"], *, inputs: Zonos3AudioSpeechInputs, params: Zonos3AudioSpeechParams | None = None, formats: AudioFormats | None = None, components: Zonos3AudioSpeechComponents | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Zonos3AudioSpeechResult: ...

    async def run(self, kind: str, *, inputs: Mapping[str, Any], params: Mapping[str, Any] | None = None, formats: Mapping[str, Any] | None = None, components: Mapping[str, Any] | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Any:
        """Runs a job and waits for it. Takes the arguments of `GGen.run`; `on_progress` and
        `on_log` run on the event loop. Cancelling the task cancels the job."""
        return await self._run_kind(kind, inputs=inputs, params=params, formats=formats, components=components, id=id, on_progress=on_progress, on_log=on_log)

    @overload
    async def fetch(self, kind: Literal["ace_step/audio.generate"], *, components: AceStepAudioGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["anima/image.generate"], *, components: AnimaImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["anyline/image.lineart"], *, components: AnylineImageLineartComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["beat_this/audio.beats"], *, components: BeatThisAudioBeatsComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["ben2/image.matte"], *, components: Ben2ImageMatteComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["birefnet/image.matte"], *, components: BirefnetImageMatteComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["birefnet:matting/image.matte"], *, components: BirefnetMattingImageMatteComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["bs_roformer/audio.separate"], *, components: BsRoformerAudioSeparateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["cohere_asr2/audio.transcribe"], *, components: CohereAsr2AudioTranscribeComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["cotracker3/video.track_points"], *, components: Cotracker3VideoTrackPointsComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["ddcolor/image.colorize"], *, components: DdcolorImageColorizeComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["depth_anything3/image.geometry"], *, components: DepthAnything3ImageGeometryComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["depth_anything3:video/video.reconstruct"], *, components: DepthAnything3VideoVideoReconstructComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["dinov2/image.embed"], *, components: Dinov2ImageEmbedComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["dwpose/image.pose"], *, components: DwposeImagePoseComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["fgt/video.inpaint"], *, components: FgtVideoInpaintComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["fibo2/image.edit"], *, components: Fibo2ImageEditComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["fibo2/image.generate"], *, components: Fibo2ImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["fish_drama3/audio.speech"], *, components: FishDrama3AudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["flux3/image.edit"], *, components: Flux3ImageEditComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["flux3/image.generate"], *, components: Flux3ImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["git/image.caption"], *, components: GitImageCaptionComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["git:vatex/video.caption"], *, components: GitVatexVideoCaptionComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["htdemucs/audio.separate"], *, components: HtdemucsAudioSeparateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["ideogram4/image.generate"], *, components: Ideogram4ImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["irodori_tts/audio.speech"], *, components: IrodoriTtsAudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["kandinsky_imagesr/image.upscale"], *, components: KandinskyImagesrImageUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["krea2/image.generate"], *, components: Krea2ImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["lama/image.inpaint"], *, components: LamaImageInpaintComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["ltx2/video.generate"], *, components: Ltx2VideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["ltx2:base/video.generate"], *, components: Ltx2BaseVideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["minimax_h3/video.generate"], *, components: MinimaxH3VideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["minimax_h3:base/video.generate"], *, components: MinimaxH3BaseVideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["minimax_h3:ref2va/video.generate"], *, components: MinimaxH3Ref2vaVideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["minimax_h3:ref2va_base/video.generate"], *, components: MinimaxH3Ref2vaBaseVideoGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["minimax_h3_image/image.edit"], *, components: MinimaxH3ImageImageEditComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["minimax_music3/audio.generate"], *, components: MinimaxMusic3AudioGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["moge2/image.geometry"], *, components: Moge2ImageGeometryComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["moge3/image.geometry"], *, components: Moge3ImageGeometryComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["moss_image/image.generate"], *, components: MossImageImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["moss_soundeffect/audio.generate"], *, components: MossSoundeffectAudioGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["moss_transcribe_diarize/audio.transcribe"], *, components: MossTranscribeDiarizeAudioTranscribeComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["nafnet/image.enhance"], *, components: NafnetImageEnhanceComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["nafnet:deblur/image.enhance"], *, components: NafnetDeblurImageEnhanceComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["qwen3_asr/audio.transcribe"], *, components: Qwen3AsrAudioTranscribeComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["qwen3_tts/audio.speech"], *, components: Qwen3TtsAudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["qwen3_tts:voicedesign/audio.speech"], *, components: Qwen3TtsVoicedesignAudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["qwen_image2_1/image.edit"], *, components: QwenImage21ImageEditComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["qwen_image2_1/image.generate"], *, components: QwenImage21ImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["real_cugan/image.upscale"], *, components: RealCuganImageUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["realesrgan/image.upscale"], *, components: RealesrganImageUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["realesrgan:animevideov3/image.upscale"], *, components: RealesrganAnimevideov3ImageUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["relay_vsr/video.upscale"], *, components: RelayVsrVideoUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["rf_detr/image.detect"], *, components: RfDetrImageDetectComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["rf_detr/video.track"], *, components: RfDetrVideoTrackComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["rife/video.interpolate"], *, components: RifeVideoInterpolateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["rtmw/image.pose"], *, components: RtmwImagePoseComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["sam/image.segment"], *, components: SamImageSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["sam2_1/image.segment"], *, components: Sam21ImageSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["sam2_1/video.segment"], *, components: Sam21VideoSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["sam3/image.segment"], *, components: Sam3ImageSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["sam3_1/image.segment"], *, components: Sam31ImageSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["sam3_1/video.segment"], *, components: Sam31VideoSegmentComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["seedvr2/video.upscale"], *, components: Seedvr2VideoUpscaleComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["sidon/audio.enhance"], *, components: SidonAudioEnhanceComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["siglip2/image.embed"], *, components: Siglip2ImageEmbedComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["siglip2/text.embed"], *, components: Siglip2TextEmbedComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["stable_audio/audio.generate"], *, components: StableAudioAudioGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["transnet2/video.shots"], *, components: Transnet2VideoShotsComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["video_depth_anything/video.geometry"], *, components: VideoDepthAnythingVideoGeometryComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["video_depth_anything:metric/video.geometry"], *, components: VideoDepthAnythingMetricVideoGeometryComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["videomae/video.classify"], *, components: VideomaeVideoClassifyComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["videoprism/text.embed"], *, components: VideoprismTextEmbedComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["videoprism/video.embed"], *, components: VideoprismVideoEmbedComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["vitmatte/image.matte"], *, components: VitmatteImageMatteComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["voice_isolator/audio.enhance"], *, components: VoiceIsolatorAudioEnhanceComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["voxcpm2/audio.speech"], *, components: Voxcpm2AudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["yue2/audio.generate"], *, components: Yue2AudioGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["yunet/image.detect_face"], *, components: YunetImageDetectFaceComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["z_image/image.generate"], *, components: ZImageImageGenerateComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["zonos2/audio.speech"], *, components: Zonos2AudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    @overload
    async def fetch(self, kind: Literal["zonos3/audio.speech"], *, components: Zonos3AudioSpeechComponents | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None: ...

    async def fetch(self, kind: str, *, components: Mapping[str, Any] | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None:
        """Downloads the weights `kind` loads, the defaults with `components` in their place, without
        running the model, and waits for it. `verify` computes the SHA-256 of each weight already in `model_dir`
        instead of trusting its record. Takes the job options of `run`."""
        await self._fetch(kind, components=components, verify=verify, id=id, on_progress=on_progress, on_log=on_log)

    async def _run_kind(self, kind: str, *, inputs: Mapping[str, Any], params: Mapping[str, Any] | None = None, formats: Mapping[str, Any] | None = None, components: Mapping[str, Any] | None = None, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> Any:
        raise NotImplementedError

    async def _fetch(self, kind: str, *, components: Mapping[str, Any] | None = None, verify: bool = False, id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None) -> None:
        raise NotImplementedError
