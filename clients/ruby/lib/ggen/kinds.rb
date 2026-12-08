# frozen_string_literal: true

# Generated from openapi.json by scripts/generate.rb.
class GGen
  # The input keys of each kind that hold files.
  MEDIA_INPUTS = {
    "ace_step/audio.generate" => [].freeze,
    "anima/image.generate" => [].freeze,
    "fibo2/image.edit" => ["images"].freeze,
    "fibo2/image.generate" => [].freeze,
    "fish_drama3/audio.speech" => ["audios"].freeze,
    "flux3/image.edit" => ["images"].freeze,
    "flux3/image.generate" => [].freeze,
    "ideogram4/image.generate" => [].freeze,
    "irodori_tts/audio.speech" => ["audios"].freeze,
    "kandinsky_imagesr/image.upscale" => ["images"].freeze,
    "krea2/image.generate" => [].freeze,
    "ltx2/video.generate" => ["images"].freeze,
    "minimax_h3_fl2va/video.generate" => ["images"].freeze,
    "minimax_h3_image/image.edit" => ["images"].freeze,
    "minimax_h3_ref2va/video.generate" => ["audios","guideAudios","guideImages","images","videos"].freeze,
    "minimax_music3/audio.generate" => [].freeze,
    "moss_image/image.generate" => [].freeze,
    "moss_soundeffect/audio.generate" => [].freeze,
    "qwen3_tts/audio.speech" => ["audios"].freeze,
    "qwen3_tts_design/audio.speech" => [].freeze,
    "qwen_image/image.edit" => ["images"].freeze,
    "qwen_image/image.generate" => [].freeze,
    "relay_vsr/video.upscale" => ["videos"].freeze,
    "seedvr2/video.upscale" => ["videos"].freeze,
    "stable_audio/audio.generate" => [].freeze,
    "voxcpm2/audio.speech" => ["audios"].freeze,
    "yue2/audio.generate" => [].freeze,
    "z_image/image.generate" => [].freeze,
    "zonos2/audio.speech" => ["audios"].freeze,
    "zonos3/audio.speech" => ["audios"].freeze,
  }.freeze

  # The result of each kind, by its outputs.
  module Kinds
    class AceStepAudioGenerate < Result; end
    class AnimaImageGenerate < Result; end
    class Fibo2ImageEdit < Result; end
    class Fibo2ImageGenerate < Result; end
    class FishDrama3AudioSpeech < Result; end
    class Flux3ImageEdit < Result; end
    class Flux3ImageGenerate < Result; end
    class Ideogram4ImageGenerate < Result; end
    class IrodoriTtsAudioSpeech < Result; end
    class KandinskyImagesrImageUpscale < Result; end
    class Krea2ImageGenerate < Result; end
    class Ltx2VideoGenerate < Result; end
    class Ltx2VideoGenerateFrames < Result; end
    class Ltx2VideoGenerateFrame < Result; end
    class Ltx2VideoGenerateAudio < Result; end
    class MinimaxH3Fl2vaVideoGenerate < Result; end
    class MinimaxH3Fl2vaVideoGenerateFrames < Result; end
    class MinimaxH3Fl2vaVideoGenerateFrame < Result; end
    class MinimaxH3Fl2vaVideoGenerateAudio < Result; end
    class MinimaxH3ImageImageEdit < Result; end
    class MinimaxH3Ref2vaVideoGenerate < Result; end
    class MinimaxH3Ref2vaVideoGenerateFrames < Result; end
    class MinimaxH3Ref2vaVideoGenerateFrame < Result; end
    class MinimaxH3Ref2vaVideoGenerateAudio < Result; end
    class MinimaxMusic3AudioGenerate < Result; end
    class MossImageImageGenerate < Result; end
    class MossSoundeffectAudioGenerate < Result; end
    class Qwen3TtsAudioSpeech < Result; end
    class Qwen3TtsDesignAudioSpeech < Result; end
    class QwenImageImageEdit < Result; end
    class QwenImageImageGenerate < Result; end
    class RelayVsrVideoUpscale < Result; end
    class RelayVsrVideoUpscaleFrames < Result; end
    class RelayVsrVideoUpscaleFrame < Result; end
    class RelayVsrVideoUpscaleAudio < Result; end
    class Seedvr2VideoUpscale < Result; end
    class Seedvr2VideoUpscaleFrames < Result; end
    class Seedvr2VideoUpscaleFrame < Result; end
    class Seedvr2VideoUpscaleAudio < Result; end
    class StableAudioAudioGenerate < Result; end
    class Voxcpm2AudioSpeech < Result; end
    class Yue2AudioGenerate < Result; end
    class ZImageImageGenerate < Result; end
    class Zonos2AudioSpeech < Result; end
    class Zonos3AudioSpeech < Result; end
  end

  # The result class of each kind under the default formats, and of a video under `images`, `image`, and
  # `audio`.
  RESULTS = {
    "ace_step/audio.generate" => { default: Kinds::AceStepAudioGenerate }.freeze,
    "anima/image.generate" => { default: Kinds::AnimaImageGenerate }.freeze,
    "fibo2/image.edit" => { default: Kinds::Fibo2ImageEdit }.freeze,
    "fibo2/image.generate" => { default: Kinds::Fibo2ImageGenerate }.freeze,
    "fish_drama3/audio.speech" => { default: Kinds::FishDrama3AudioSpeech }.freeze,
    "flux3/image.edit" => { default: Kinds::Flux3ImageEdit }.freeze,
    "flux3/image.generate" => { default: Kinds::Flux3ImageGenerate }.freeze,
    "ideogram4/image.generate" => { default: Kinds::Ideogram4ImageGenerate }.freeze,
    "irodori_tts/audio.speech" => { default: Kinds::IrodoriTtsAudioSpeech }.freeze,
    "kandinsky_imagesr/image.upscale" => { default: Kinds::KandinskyImagesrImageUpscale }.freeze,
    "krea2/image.generate" => { default: Kinds::Krea2ImageGenerate }.freeze,
    "ltx2/video.generate" => { default: Kinds::Ltx2VideoGenerate, frames: Kinds::Ltx2VideoGenerateFrames, frame: Kinds::Ltx2VideoGenerateFrame, audio: Kinds::Ltx2VideoGenerateAudio }.freeze,
    "minimax_h3_fl2va/video.generate" => { default: Kinds::MinimaxH3Fl2vaVideoGenerate, frames: Kinds::MinimaxH3Fl2vaVideoGenerateFrames, frame: Kinds::MinimaxH3Fl2vaVideoGenerateFrame, audio: Kinds::MinimaxH3Fl2vaVideoGenerateAudio }.freeze,
    "minimax_h3_image/image.edit" => { default: Kinds::MinimaxH3ImageImageEdit }.freeze,
    "minimax_h3_ref2va/video.generate" => { default: Kinds::MinimaxH3Ref2vaVideoGenerate, frames: Kinds::MinimaxH3Ref2vaVideoGenerateFrames, frame: Kinds::MinimaxH3Ref2vaVideoGenerateFrame, audio: Kinds::MinimaxH3Ref2vaVideoGenerateAudio }.freeze,
    "minimax_music3/audio.generate" => { default: Kinds::MinimaxMusic3AudioGenerate }.freeze,
    "moss_image/image.generate" => { default: Kinds::MossImageImageGenerate }.freeze,
    "moss_soundeffect/audio.generate" => { default: Kinds::MossSoundeffectAudioGenerate }.freeze,
    "qwen3_tts/audio.speech" => { default: Kinds::Qwen3TtsAudioSpeech }.freeze,
    "qwen3_tts_design/audio.speech" => { default: Kinds::Qwen3TtsDesignAudioSpeech }.freeze,
    "qwen_image/image.edit" => { default: Kinds::QwenImageImageEdit }.freeze,
    "qwen_image/image.generate" => { default: Kinds::QwenImageImageGenerate }.freeze,
    "relay_vsr/video.upscale" => { default: Kinds::RelayVsrVideoUpscale, frames: Kinds::RelayVsrVideoUpscaleFrames, frame: Kinds::RelayVsrVideoUpscaleFrame, audio: Kinds::RelayVsrVideoUpscaleAudio }.freeze,
    "seedvr2/video.upscale" => { default: Kinds::Seedvr2VideoUpscale, frames: Kinds::Seedvr2VideoUpscaleFrames, frame: Kinds::Seedvr2VideoUpscaleFrame, audio: Kinds::Seedvr2VideoUpscaleAudio }.freeze,
    "stable_audio/audio.generate" => { default: Kinds::StableAudioAudioGenerate }.freeze,
    "voxcpm2/audio.speech" => { default: Kinds::Voxcpm2AudioSpeech }.freeze,
    "yue2/audio.generate" => { default: Kinds::Yue2AudioGenerate }.freeze,
    "z_image/image.generate" => { default: Kinds::ZImageImageGenerate }.freeze,
    "zonos2/audio.speech" => { default: Kinds::Zonos2AudioSpeech }.freeze,
    "zonos3/audio.speech" => { default: Kinds::Zonos3AudioSpeech }.freeze,
  }.freeze
end
