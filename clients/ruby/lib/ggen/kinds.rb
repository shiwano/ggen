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
    "minimax_h3_ref2va/audio.generate" => ["audios","images"].freeze,
    "minimax_h3_ref2va/image.generate" => ["images"].freeze,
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
    class MinimaxH3Fl2vaVideoGenerate < Result; end
    class MinimaxH3Fl2vaVideoGenerateFrames < Result; end
    class MinimaxH3ImageImageEdit < Result; end
    class MinimaxH3Ref2vaAudioGenerate < Result; end
    class MinimaxH3Ref2vaImageGenerate < Result; end
    class MinimaxH3Ref2vaVideoGenerate < Result; end
    class MinimaxH3Ref2vaVideoGenerateFrames < Result; end
    class MinimaxMusic3AudioGenerate < Result; end
    class MossImageImageGenerate < Result; end
    class MossSoundeffectAudioGenerate < Result; end
    class Qwen3TtsAudioSpeech < Result; end
    class Qwen3TtsDesignAudioSpeech < Result; end
    class QwenImageImageEdit < Result; end
    class QwenImageImageGenerate < Result; end
    class RelayVsrVideoUpscale < Result; end
    class RelayVsrVideoUpscaleFrames < Result; end
    class Seedvr2VideoUpscale < Result; end
    class Seedvr2VideoUpscaleFrames < Result; end
    class StableAudioAudioGenerate < Result; end
    class Voxcpm2AudioSpeech < Result; end
    class Yue2AudioGenerate < Result; end
    class ZImageImageGenerate < Result; end
    class Zonos2AudioSpeech < Result; end
    class Zonos3AudioSpeech < Result; end
  end

  # The result class of each kind, and of its frames when `formats.video` is `png`.
  RESULTS = {
    "ace_step/audio.generate" => [Kinds::AceStepAudioGenerate, nil].freeze,
    "anima/image.generate" => [Kinds::AnimaImageGenerate, nil].freeze,
    "fibo2/image.edit" => [Kinds::Fibo2ImageEdit, nil].freeze,
    "fibo2/image.generate" => [Kinds::Fibo2ImageGenerate, nil].freeze,
    "fish_drama3/audio.speech" => [Kinds::FishDrama3AudioSpeech, nil].freeze,
    "flux3/image.edit" => [Kinds::Flux3ImageEdit, nil].freeze,
    "flux3/image.generate" => [Kinds::Flux3ImageGenerate, nil].freeze,
    "ideogram4/image.generate" => [Kinds::Ideogram4ImageGenerate, nil].freeze,
    "irodori_tts/audio.speech" => [Kinds::IrodoriTtsAudioSpeech, nil].freeze,
    "kandinsky_imagesr/image.upscale" => [Kinds::KandinskyImagesrImageUpscale, nil].freeze,
    "krea2/image.generate" => [Kinds::Krea2ImageGenerate, nil].freeze,
    "ltx2/video.generate" => [Kinds::Ltx2VideoGenerate, Kinds::Ltx2VideoGenerateFrames].freeze,
    "minimax_h3_fl2va/video.generate" => [Kinds::MinimaxH3Fl2vaVideoGenerate, Kinds::MinimaxH3Fl2vaVideoGenerateFrames].freeze,
    "minimax_h3_image/image.edit" => [Kinds::MinimaxH3ImageImageEdit, nil].freeze,
    "minimax_h3_ref2va/audio.generate" => [Kinds::MinimaxH3Ref2vaAudioGenerate, nil].freeze,
    "minimax_h3_ref2va/image.generate" => [Kinds::MinimaxH3Ref2vaImageGenerate, nil].freeze,
    "minimax_h3_ref2va/video.generate" => [Kinds::MinimaxH3Ref2vaVideoGenerate, Kinds::MinimaxH3Ref2vaVideoGenerateFrames].freeze,
    "minimax_music3/audio.generate" => [Kinds::MinimaxMusic3AudioGenerate, nil].freeze,
    "moss_image/image.generate" => [Kinds::MossImageImageGenerate, nil].freeze,
    "moss_soundeffect/audio.generate" => [Kinds::MossSoundeffectAudioGenerate, nil].freeze,
    "qwen3_tts/audio.speech" => [Kinds::Qwen3TtsAudioSpeech, nil].freeze,
    "qwen3_tts_design/audio.speech" => [Kinds::Qwen3TtsDesignAudioSpeech, nil].freeze,
    "qwen_image/image.edit" => [Kinds::QwenImageImageEdit, nil].freeze,
    "qwen_image/image.generate" => [Kinds::QwenImageImageGenerate, nil].freeze,
    "relay_vsr/video.upscale" => [Kinds::RelayVsrVideoUpscale, Kinds::RelayVsrVideoUpscaleFrames].freeze,
    "seedvr2/video.upscale" => [Kinds::Seedvr2VideoUpscale, Kinds::Seedvr2VideoUpscaleFrames].freeze,
    "stable_audio/audio.generate" => [Kinds::StableAudioAudioGenerate, nil].freeze,
    "voxcpm2/audio.speech" => [Kinds::Voxcpm2AudioSpeech, nil].freeze,
    "yue2/audio.generate" => [Kinds::Yue2AudioGenerate, nil].freeze,
    "z_image/image.generate" => [Kinds::ZImageImageGenerate, nil].freeze,
    "zonos2/audio.speech" => [Kinds::Zonos2AudioSpeech, nil].freeze,
    "zonos3/audio.speech" => [Kinds::Zonos3AudioSpeech, nil].freeze,
  }.freeze
end
