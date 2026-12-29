# frozen_string_literal: true

# Generated from openapi.json by scripts/generate.rb.
class GGen
  # The input keys of each kind that hold files.
  MEDIA_INPUTS = {
    "ace_step/audio.generate" => [].freeze,
    "anima/image.generate" => [].freeze,
    "anyline/image.lineart" => ["images"].freeze,
    "beat_this/audio.beats" => ["audios"].freeze,
    "ben2/image.matte" => ["images"].freeze,
    "birefnet/image.matte" => ["images"].freeze,
    "birefnet:matting/image.matte" => ["images"].freeze,
    "bs_roformer/audio.separate" => ["audios"].freeze,
    "cohere_asr2/audio.transcribe" => ["audios"].freeze,
    "cotracker3/video.track_points" => ["videos"].freeze,
    "ddcolor/image.colorize" => ["images"].freeze,
    "depth_anything3/image.geometry" => ["images"].freeze,
    "depth_anything3:video/video.reconstruct" => ["videos"].freeze,
    "dinov2/image.embed" => ["images"].freeze,
    "dwpose/image.pose" => ["images"].freeze,
    "fgt/video.inpaint" => ["masks","videos"].freeze,
    "fibo2/image.edit" => ["images"].freeze,
    "fibo2/image.generate" => [].freeze,
    "fish_drama3/audio.speech" => ["previousTakes","references"].freeze,
    "flux3/image.edit" => ["images"].freeze,
    "flux3/image.generate" => [].freeze,
    "git/image.caption" => ["images"].freeze,
    "git:vatex/video.caption" => ["videos"].freeze,
    "htdemucs/audio.separate" => ["audios"].freeze,
    "ideogram4/image.generate" => [].freeze,
    "irodori_tts/audio.speech" => ["references"].freeze,
    "kandinsky_imagesr/image.upscale" => ["images"].freeze,
    "krea2/image.generate" => [].freeze,
    "lama/image.inpaint" => ["images","masks"].freeze,
    "ltx2/video.generate" => ["images"].freeze,
    "ltx2:base/video.generate" => ["images"].freeze,
    "minimax_h3/video.generate" => ["images"].freeze,
    "minimax_h3:base/video.generate" => ["images"].freeze,
    "minimax_h3:ref2va/video.generate" => ["audios","guideAudios","guideImages","images","videos"].freeze,
    "minimax_h3:ref2va_base/video.generate" => ["audios","guideAudios","guideImages","images","videos"].freeze,
    "minimax_h3_image/image.edit" => ["images"].freeze,
    "minimax_music3/audio.generate" => [].freeze,
    "moge2/image.geometry" => ["images"].freeze,
    "moge3/image.geometry" => ["images"].freeze,
    "moss_image/image.generate" => [].freeze,
    "moss_soundeffect/audio.generate" => [].freeze,
    "moss_transcribe_diarize/audio.transcribe" => ["audios"].freeze,
    "nafnet/image.enhance" => ["images"].freeze,
    "nafnet:deblur/image.enhance" => ["images"].freeze,
    "qwen3_asr/audio.transcribe" => ["audios"].freeze,
    "qwen3_tts/audio.speech" => ["references"].freeze,
    "qwen3_tts:voicedesign/audio.speech" => [].freeze,
    "qwen_image2_1/image.edit" => ["images"].freeze,
    "qwen_image2_1/image.generate" => [].freeze,
    "real_cugan/image.upscale" => ["images"].freeze,
    "realesrgan/image.upscale" => ["images"].freeze,
    "realesrgan:animevideov3/image.upscale" => ["images"].freeze,
    "relay_vsr/video.upscale" => ["videos"].freeze,
    "rf_detr/image.detect" => ["images"].freeze,
    "rf_detr/video.track" => ["videos"].freeze,
    "rife/video.interpolate" => ["videos"].freeze,
    "rtmw/image.pose" => ["images"].freeze,
    "sam/image.segment" => ["images"].freeze,
    "sam2_1/image.segment" => ["images"].freeze,
    "sam2_1/video.segment" => ["videos"].freeze,
    "sam3/image.segment" => ["images"].freeze,
    "sam3_1/image.segment" => ["images"].freeze,
    "sam3_1/video.segment" => ["videos"].freeze,
    "seedvr2/video.upscale" => ["videos"].freeze,
    "sidon/audio.enhance" => ["audios"].freeze,
    "siglip2/image.embed" => ["images"].freeze,
    "siglip2/text.embed" => [].freeze,
    "stable_audio/audio.generate" => [].freeze,
    "transnet2/video.shots" => ["videos"].freeze,
    "video_depth_anything/video.geometry" => ["videos"].freeze,
    "video_depth_anything:metric/video.geometry" => ["videos"].freeze,
    "videomae/video.classify" => ["videos"].freeze,
    "videoprism/text.embed" => [].freeze,
    "videoprism/video.embed" => ["videos"].freeze,
    "vitmatte/image.matte" => ["images","masks"].freeze,
    "voice_isolator/audio.enhance" => ["audios"].freeze,
    "voxcpm2/audio.speech" => ["references"].freeze,
    "yue2/audio.generate" => [].freeze,
    "yunet/image.detect_face" => ["images"].freeze,
    "z_image/image.generate" => [].freeze,
    "zonos2/audio.speech" => ["references"].freeze,
    "zonos3/audio.speech" => ["references"].freeze,
  }.freeze

  # The result of each kind, by its outputs.
  module Kinds
    class AceStepAudioGenerate < Result; end
    class AnimaImageGenerate < Result; end
    class AnylineImageLineart < Result; end
    class BeatThisAudioBeats < Result; end
    class Ben2ImageMatte < Result; end
    class BirefnetImageMatte < Result; end
    class BirefnetMattingImageMatte < Result; end
    class BsRoformerAudioSeparate < Result; end
    class CohereAsr2AudioTranscribe < Result; end
    class Cotracker3VideoTrackPoints < Result; end
    class DdcolorImageColorize < Result; end
    class DepthAnything3ImageGeometry < Result; end
    class DepthAnything3VideoVideoReconstruct < Result; end
    class Dinov2ImageEmbed < Result; end
    class DwposeImagePose < Result; end
    class FgtVideoInpaint < Result; end
    class FgtVideoInpaintVideoFrames < Result; end
    class FgtVideoInpaintFrames < Result; end
    class FgtVideoInpaintFrame < Result; end
    class FgtVideoInpaintAudio < Result; end
    class Fibo2ImageEdit < Result; end
    class Fibo2ImageGenerate < Result; end
    class FishDrama3AudioSpeech < Result; end
    class Flux3ImageEdit < Result; end
    class Flux3ImageGenerate < Result; end
    class GitImageCaption < Result; end
    class GitVatexVideoCaption < Result; end
    class HtdemucsAudioSeparate < Result; end
    class Ideogram4ImageGenerate < Result; end
    class IrodoriTtsAudioSpeech < Result; end
    class KandinskyImagesrImageUpscale < Result; end
    class Krea2ImageGenerate < Result; end
    class LamaImageInpaint < Result; end
    class Ltx2VideoGenerate < Result; end
    class Ltx2VideoGenerateVideoFrames < Result; end
    class Ltx2VideoGenerateFrames < Result; end
    class Ltx2VideoGenerateFrame < Result; end
    class Ltx2VideoGenerateAudio < Result; end
    class Ltx2BaseVideoGenerate < Result; end
    class Ltx2BaseVideoGenerateVideoFrames < Result; end
    class Ltx2BaseVideoGenerateFrames < Result; end
    class Ltx2BaseVideoGenerateFrame < Result; end
    class Ltx2BaseVideoGenerateAudio < Result; end
    class MinimaxH3VideoGenerate < Result; end
    class MinimaxH3VideoGenerateVideoFrames < Result; end
    class MinimaxH3VideoGenerateFrames < Result; end
    class MinimaxH3VideoGenerateFrame < Result; end
    class MinimaxH3VideoGenerateAudio < Result; end
    class MinimaxH3BaseVideoGenerate < Result; end
    class MinimaxH3BaseVideoGenerateVideoFrames < Result; end
    class MinimaxH3BaseVideoGenerateFrames < Result; end
    class MinimaxH3BaseVideoGenerateFrame < Result; end
    class MinimaxH3BaseVideoGenerateAudio < Result; end
    class MinimaxH3Ref2vaVideoGenerate < Result; end
    class MinimaxH3Ref2vaVideoGenerateVideoFrames < Result; end
    class MinimaxH3Ref2vaVideoGenerateFrames < Result; end
    class MinimaxH3Ref2vaVideoGenerateFrame < Result; end
    class MinimaxH3Ref2vaVideoGenerateAudio < Result; end
    class MinimaxH3Ref2vaBaseVideoGenerate < Result; end
    class MinimaxH3Ref2vaBaseVideoGenerateVideoFrames < Result; end
    class MinimaxH3Ref2vaBaseVideoGenerateFrames < Result; end
    class MinimaxH3Ref2vaBaseVideoGenerateFrame < Result; end
    class MinimaxH3Ref2vaBaseVideoGenerateAudio < Result; end
    class MinimaxH3ImageImageEdit < Result; end
    class MinimaxMusic3AudioGenerate < Result; end
    class Moge2ImageGeometry < Result; end
    class Moge3ImageGeometry < Result; end
    class MossImageImageGenerate < Result; end
    class MossSoundeffectAudioGenerate < Result; end
    class MossTranscribeDiarizeAudioTranscribe < Result; end
    class NafnetImageEnhance < Result; end
    class NafnetDeblurImageEnhance < Result; end
    class Qwen3AsrAudioTranscribe < Result; end
    class Qwen3TtsAudioSpeech < Result; end
    class Qwen3TtsVoicedesignAudioSpeech < Result; end
    class QwenImage21ImageEdit < Result; end
    class QwenImage21ImageGenerate < Result; end
    class RealCuganImageUpscale < Result; end
    class RealesrganImageUpscale < Result; end
    class RealesrganAnimevideov3ImageUpscale < Result; end
    class RelayVsrVideoUpscale < Result; end
    class RelayVsrVideoUpscaleVideoFrames < Result; end
    class RelayVsrVideoUpscaleFrames < Result; end
    class RelayVsrVideoUpscaleFrame < Result; end
    class RelayVsrVideoUpscaleAudio < Result; end
    class RfDetrImageDetect < Result; end
    class RfDetrVideoTrack < Result; end
    class RifeVideoInterpolate < Result; end
    class RifeVideoInterpolateVideoFrames < Result; end
    class RifeVideoInterpolateFrames < Result; end
    class RifeVideoInterpolateFrame < Result; end
    class RifeVideoInterpolateAudio < Result; end
    class RtmwImagePose < Result; end
    class SamImageSegment < Result; end
    class Sam21ImageSegment < Result; end
    class Sam21VideoSegment < Result; end
    class Sam21VideoSegmentVideoFrames < Result; end
    class Sam21VideoSegmentFrames < Result; end
    class Sam21VideoSegmentFrame < Result; end
    class Sam3ImageSegment < Result; end
    class Sam31ImageSegment < Result; end
    class Sam31VideoSegment < Result; end
    class Sam31VideoSegmentVideoFrames < Result; end
    class Sam31VideoSegmentFrames < Result; end
    class Sam31VideoSegmentFrame < Result; end
    class Seedvr2VideoUpscale < Result; end
    class Seedvr2VideoUpscaleVideoFrames < Result; end
    class Seedvr2VideoUpscaleFrames < Result; end
    class Seedvr2VideoUpscaleFrame < Result; end
    class Seedvr2VideoUpscaleAudio < Result; end
    class SidonAudioEnhance < Result; end
    class Siglip2ImageEmbed < Result; end
    class Siglip2TextEmbed < Result; end
    class StableAudioAudioGenerate < Result; end
    class Transnet2VideoShots < Result; end
    class VideoDepthAnythingVideoGeometry < Result; end
    class VideoDepthAnythingVideoGeometryVideoFrames < Result; end
    class VideoDepthAnythingVideoGeometryFrames < Result; end
    class VideoDepthAnythingVideoGeometryFrame < Result; end
    class VideoDepthAnythingVideoGeometryRaster < Result; end
    class VideoDepthAnythingMetricVideoGeometry < Result; end
    class VideoDepthAnythingMetricVideoGeometryVideoFrames < Result; end
    class VideoDepthAnythingMetricVideoGeometryFrames < Result; end
    class VideoDepthAnythingMetricVideoGeometryFrame < Result; end
    class VideoDepthAnythingMetricVideoGeometryRaster < Result; end
    class VideomaeVideoClassify < Result; end
    class VideoprismTextEmbed < Result; end
    class VideoprismVideoEmbed < Result; end
    class VitmatteImageMatte < Result; end
    class VoiceIsolatorAudioEnhance < Result; end
    class Voxcpm2AudioSpeech < Result; end
    class Yue2AudioGenerate < Result; end
    class YunetImageDetectFace < Result; end
    class ZImageImageGenerate < Result; end
    class Zonos2AudioSpeech < Result; end
    class Zonos3AudioSpeech < Result; end
  end

  # The result class of each kind under the default formats, and of a video under `frames`, `images`,
  # `image`, `audio`, and `raster`.
  RESULTS = {
    "ace_step/audio.generate" => { default: Kinds::AceStepAudioGenerate }.freeze,
    "anima/image.generate" => { default: Kinds::AnimaImageGenerate }.freeze,
    "anyline/image.lineart" => { default: Kinds::AnylineImageLineart }.freeze,
    "beat_this/audio.beats" => { default: Kinds::BeatThisAudioBeats }.freeze,
    "ben2/image.matte" => { default: Kinds::Ben2ImageMatte }.freeze,
    "birefnet/image.matte" => { default: Kinds::BirefnetImageMatte }.freeze,
    "birefnet:matting/image.matte" => { default: Kinds::BirefnetMattingImageMatte }.freeze,
    "bs_roformer/audio.separate" => { default: Kinds::BsRoformerAudioSeparate }.freeze,
    "cohere_asr2/audio.transcribe" => { default: Kinds::CohereAsr2AudioTranscribe }.freeze,
    "cotracker3/video.track_points" => { default: Kinds::Cotracker3VideoTrackPoints }.freeze,
    "ddcolor/image.colorize" => { default: Kinds::DdcolorImageColorize }.freeze,
    "depth_anything3/image.geometry" => { default: Kinds::DepthAnything3ImageGeometry }.freeze,
    "depth_anything3:video/video.reconstruct" => { default: Kinds::DepthAnything3VideoVideoReconstruct }.freeze,
    "dinov2/image.embed" => { default: Kinds::Dinov2ImageEmbed }.freeze,
    "dwpose/image.pose" => { default: Kinds::DwposeImagePose }.freeze,
    "fgt/video.inpaint" => { default: Kinds::FgtVideoInpaint, videoframes: Kinds::FgtVideoInpaintVideoFrames, frames: Kinds::FgtVideoInpaintFrames, frame: Kinds::FgtVideoInpaintFrame, audio: Kinds::FgtVideoInpaintAudio }.freeze,
    "fibo2/image.edit" => { default: Kinds::Fibo2ImageEdit }.freeze,
    "fibo2/image.generate" => { default: Kinds::Fibo2ImageGenerate }.freeze,
    "fish_drama3/audio.speech" => { default: Kinds::FishDrama3AudioSpeech }.freeze,
    "flux3/image.edit" => { default: Kinds::Flux3ImageEdit }.freeze,
    "flux3/image.generate" => { default: Kinds::Flux3ImageGenerate }.freeze,
    "git/image.caption" => { default: Kinds::GitImageCaption }.freeze,
    "git:vatex/video.caption" => { default: Kinds::GitVatexVideoCaption }.freeze,
    "htdemucs/audio.separate" => { default: Kinds::HtdemucsAudioSeparate }.freeze,
    "ideogram4/image.generate" => { default: Kinds::Ideogram4ImageGenerate }.freeze,
    "irodori_tts/audio.speech" => { default: Kinds::IrodoriTtsAudioSpeech }.freeze,
    "kandinsky_imagesr/image.upscale" => { default: Kinds::KandinskyImagesrImageUpscale }.freeze,
    "krea2/image.generate" => { default: Kinds::Krea2ImageGenerate }.freeze,
    "lama/image.inpaint" => { default: Kinds::LamaImageInpaint }.freeze,
    "ltx2/video.generate" => { default: Kinds::Ltx2VideoGenerate, videoframes: Kinds::Ltx2VideoGenerateVideoFrames, frames: Kinds::Ltx2VideoGenerateFrames, frame: Kinds::Ltx2VideoGenerateFrame, audio: Kinds::Ltx2VideoGenerateAudio }.freeze,
    "ltx2:base/video.generate" => { default: Kinds::Ltx2BaseVideoGenerate, videoframes: Kinds::Ltx2BaseVideoGenerateVideoFrames, frames: Kinds::Ltx2BaseVideoGenerateFrames, frame: Kinds::Ltx2BaseVideoGenerateFrame, audio: Kinds::Ltx2BaseVideoGenerateAudio }.freeze,
    "minimax_h3/video.generate" => { default: Kinds::MinimaxH3VideoGenerate, videoframes: Kinds::MinimaxH3VideoGenerateVideoFrames, frames: Kinds::MinimaxH3VideoGenerateFrames, frame: Kinds::MinimaxH3VideoGenerateFrame, audio: Kinds::MinimaxH3VideoGenerateAudio }.freeze,
    "minimax_h3:base/video.generate" => { default: Kinds::MinimaxH3BaseVideoGenerate, videoframes: Kinds::MinimaxH3BaseVideoGenerateVideoFrames, frames: Kinds::MinimaxH3BaseVideoGenerateFrames, frame: Kinds::MinimaxH3BaseVideoGenerateFrame, audio: Kinds::MinimaxH3BaseVideoGenerateAudio }.freeze,
    "minimax_h3:ref2va/video.generate" => { default: Kinds::MinimaxH3Ref2vaVideoGenerate, videoframes: Kinds::MinimaxH3Ref2vaVideoGenerateVideoFrames, frames: Kinds::MinimaxH3Ref2vaVideoGenerateFrames, frame: Kinds::MinimaxH3Ref2vaVideoGenerateFrame, audio: Kinds::MinimaxH3Ref2vaVideoGenerateAudio }.freeze,
    "minimax_h3:ref2va_base/video.generate" => { default: Kinds::MinimaxH3Ref2vaBaseVideoGenerate, videoframes: Kinds::MinimaxH3Ref2vaBaseVideoGenerateVideoFrames, frames: Kinds::MinimaxH3Ref2vaBaseVideoGenerateFrames, frame: Kinds::MinimaxH3Ref2vaBaseVideoGenerateFrame, audio: Kinds::MinimaxH3Ref2vaBaseVideoGenerateAudio }.freeze,
    "minimax_h3_image/image.edit" => { default: Kinds::MinimaxH3ImageImageEdit }.freeze,
    "minimax_music3/audio.generate" => { default: Kinds::MinimaxMusic3AudioGenerate }.freeze,
    "moge2/image.geometry" => { default: Kinds::Moge2ImageGeometry }.freeze,
    "moge3/image.geometry" => { default: Kinds::Moge3ImageGeometry }.freeze,
    "moss_image/image.generate" => { default: Kinds::MossImageImageGenerate }.freeze,
    "moss_soundeffect/audio.generate" => { default: Kinds::MossSoundeffectAudioGenerate }.freeze,
    "moss_transcribe_diarize/audio.transcribe" => { default: Kinds::MossTranscribeDiarizeAudioTranscribe }.freeze,
    "nafnet/image.enhance" => { default: Kinds::NafnetImageEnhance }.freeze,
    "nafnet:deblur/image.enhance" => { default: Kinds::NafnetDeblurImageEnhance }.freeze,
    "qwen3_asr/audio.transcribe" => { default: Kinds::Qwen3AsrAudioTranscribe }.freeze,
    "qwen3_tts/audio.speech" => { default: Kinds::Qwen3TtsAudioSpeech }.freeze,
    "qwen3_tts:voicedesign/audio.speech" => { default: Kinds::Qwen3TtsVoicedesignAudioSpeech }.freeze,
    "qwen_image2_1/image.edit" => { default: Kinds::QwenImage21ImageEdit }.freeze,
    "qwen_image2_1/image.generate" => { default: Kinds::QwenImage21ImageGenerate }.freeze,
    "real_cugan/image.upscale" => { default: Kinds::RealCuganImageUpscale }.freeze,
    "realesrgan/image.upscale" => { default: Kinds::RealesrganImageUpscale }.freeze,
    "realesrgan:animevideov3/image.upscale" => { default: Kinds::RealesrganAnimevideov3ImageUpscale }.freeze,
    "relay_vsr/video.upscale" => { default: Kinds::RelayVsrVideoUpscale, videoframes: Kinds::RelayVsrVideoUpscaleVideoFrames, frames: Kinds::RelayVsrVideoUpscaleFrames, frame: Kinds::RelayVsrVideoUpscaleFrame, audio: Kinds::RelayVsrVideoUpscaleAudio }.freeze,
    "rf_detr/image.detect" => { default: Kinds::RfDetrImageDetect }.freeze,
    "rf_detr/video.track" => { default: Kinds::RfDetrVideoTrack }.freeze,
    "rife/video.interpolate" => { default: Kinds::RifeVideoInterpolate, videoframes: Kinds::RifeVideoInterpolateVideoFrames, frames: Kinds::RifeVideoInterpolateFrames, frame: Kinds::RifeVideoInterpolateFrame, audio: Kinds::RifeVideoInterpolateAudio }.freeze,
    "rtmw/image.pose" => { default: Kinds::RtmwImagePose }.freeze,
    "sam/image.segment" => { default: Kinds::SamImageSegment }.freeze,
    "sam2_1/image.segment" => { default: Kinds::Sam21ImageSegment }.freeze,
    "sam2_1/video.segment" => { default: Kinds::Sam21VideoSegment, videoframes: Kinds::Sam21VideoSegmentVideoFrames, frames: Kinds::Sam21VideoSegmentFrames, frame: Kinds::Sam21VideoSegmentFrame }.freeze,
    "sam3/image.segment" => { default: Kinds::Sam3ImageSegment }.freeze,
    "sam3_1/image.segment" => { default: Kinds::Sam31ImageSegment }.freeze,
    "sam3_1/video.segment" => { default: Kinds::Sam31VideoSegment, videoframes: Kinds::Sam31VideoSegmentVideoFrames, frames: Kinds::Sam31VideoSegmentFrames, frame: Kinds::Sam31VideoSegmentFrame }.freeze,
    "seedvr2/video.upscale" => { default: Kinds::Seedvr2VideoUpscale, videoframes: Kinds::Seedvr2VideoUpscaleVideoFrames, frames: Kinds::Seedvr2VideoUpscaleFrames, frame: Kinds::Seedvr2VideoUpscaleFrame, audio: Kinds::Seedvr2VideoUpscaleAudio }.freeze,
    "sidon/audio.enhance" => { default: Kinds::SidonAudioEnhance }.freeze,
    "siglip2/image.embed" => { default: Kinds::Siglip2ImageEmbed }.freeze,
    "siglip2/text.embed" => { default: Kinds::Siglip2TextEmbed }.freeze,
    "stable_audio/audio.generate" => { default: Kinds::StableAudioAudioGenerate }.freeze,
    "transnet2/video.shots" => { default: Kinds::Transnet2VideoShots }.freeze,
    "video_depth_anything/video.geometry" => { default: Kinds::VideoDepthAnythingVideoGeometry, videoframes: Kinds::VideoDepthAnythingVideoGeometryVideoFrames, frames: Kinds::VideoDepthAnythingVideoGeometryFrames, frame: Kinds::VideoDepthAnythingVideoGeometryFrame, raster: Kinds::VideoDepthAnythingVideoGeometryRaster }.freeze,
    "video_depth_anything:metric/video.geometry" => { default: Kinds::VideoDepthAnythingMetricVideoGeometry, videoframes: Kinds::VideoDepthAnythingMetricVideoGeometryVideoFrames, frames: Kinds::VideoDepthAnythingMetricVideoGeometryFrames, frame: Kinds::VideoDepthAnythingMetricVideoGeometryFrame, raster: Kinds::VideoDepthAnythingMetricVideoGeometryRaster }.freeze,
    "videomae/video.classify" => { default: Kinds::VideomaeVideoClassify }.freeze,
    "videoprism/text.embed" => { default: Kinds::VideoprismTextEmbed }.freeze,
    "videoprism/video.embed" => { default: Kinds::VideoprismVideoEmbed }.freeze,
    "vitmatte/image.matte" => { default: Kinds::VitmatteImageMatte }.freeze,
    "voice_isolator/audio.enhance" => { default: Kinds::VoiceIsolatorAudioEnhance }.freeze,
    "voxcpm2/audio.speech" => { default: Kinds::Voxcpm2AudioSpeech }.freeze,
    "yue2/audio.generate" => { default: Kinds::Yue2AudioGenerate }.freeze,
    "yunet/image.detect_face" => { default: Kinds::YunetImageDetectFace }.freeze,
    "z_image/image.generate" => { default: Kinds::ZImageImageGenerate }.freeze,
    "zonos2/audio.speech" => { default: Kinds::Zonos2AudioSpeech }.freeze,
    "zonos3/audio.speech" => { default: Kinds::Zonos3AudioSpeech }.freeze,
  }.freeze
end
