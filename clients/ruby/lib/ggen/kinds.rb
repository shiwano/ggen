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
    "chatterbox/audio.revoice" => ["audios","references"].freeze,
    "chatterbox/audio.speech" => ["references"].freeze,
    "cohere_asr2/audio.transcribe" => ["audios"].freeze,
    "cosyvoice3/audio.revoice" => ["audios","references"].freeze,
    "cosyvoice3/audio.speech" => ["references"].freeze,
    "cotracker3/video.track" => ["videos"].freeze,
    "ddcolor/image.colorize" => ["images"].freeze,
    "depth_anything3/image.geometry" => ["images"].freeze,
    "depth_anything3:video/video.geometry" => ["videos"].freeze,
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
    "meanvc2/audio.revoice" => ["audios","references"].freeze,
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
    "yunet/image.detect" => ["images"].freeze,
    "z_image/image.generate" => [].freeze,
    "zonos2/audio.speech" => ["references"].freeze,
    "zonos3/audio.speech" => ["references"].freeze,
  }.freeze

  class Audio < Output
    attr_reader :sample_rate
    attr_reader :channels

    def initialize(output, moves)
      super
      @sample_rate = output[:sampleRate]
      @channels = output[:channels]
    end
  end

  # `Beats` as JSON.
  class Beats < JsonOutput
    # `beats`: Each beat's time in seconds from the start of the audio, in order.
    # `downbeats`: The beats that start a bar, in order.
    Content = Data.define(:beats, :downbeats) do
      def self.from_json(json) = new(beats: json[:beats], downbeats: json[:downbeats])
    end
  end

  # `Cameras` as JSON.
  class Cameras < JsonOutput
    # The camera that a frame of a video was taken with.
    # `intrinsics`: The 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5).
    # `extrinsics`: The 3×4 matrix [R | t], row by row: the point p of the world is at R p + t from the camera, X to the right, Y down and Z forward.
    Camera = Data.define(:intrinsics, :extrinsics) do
      def self.from_json(json) = new(intrinsics: json[:intrinsics], extrinsics: json[:extrinsics])
    end
    # `fps`: The frame rate of the video.
    # `cameras`: One for each frame.
    Content = Data.define(:fps, :cameras) do
      def self.from_json(json) = new(fps: json[:fps], cameras: json[:cameras].map { |v| Camera.from_json(v) })
    end
  end

  # `Caption` as JSON.
  class Caption < JsonOutput
    # `text`: What the image or video shows, in English.
    Content = Data.define(:text) do
      def self.from_json(json) = new(text: json[:text])
    end
  end

  # `Classes` as JSON.
  class Classes < JsonOutput
    # How likely a class is.
    # `label`: The name of the class.
    # `score`: From 0 to 1. Those of all classes add up to 1.
    ClassScore = Data.define(:label, :score) do
      def self.from_json(json) = new(label: json[:label], score: json[:score])
    end
    # `classes`: Every class of the model, by descending score.
    Content = Data.define(:classes) do
      def self.from_json(json) = new(classes: json[:classes].map { |v| ClassScore.from_json(v) })
    end
  end

  # `Detections` as JSON.
  class Detections < JsonOutput
    # `label`: The name of the object's class, or the prompt that names it.
    # `score`: From 0 to 1.
    Detection = Data.define(:box, :label, :score) do
      def self.from_json(json) = new(box: json[:box], label: json[:label], score: json[:score])
    end
    # `detections`: The objects found, by descending score.
    Content = Data.define(:detections) do
      def self.from_json(json) = new(detections: json[:detections].map { |v| Detection.from_json(v) })
    end
  end

  # `Embedding` as JSON.
  class Embedding < JsonOutput
    # `vector`: Unit length: the dot product of two vectors is their cosine similarity.
    Content = Data.define(:vector) do
      def self.from_json(json) = new(vector: json[:vector])
    end
  end

  # `Faces` as JSON.
  class Faces < JsonOutput
    # A point of a face.
    # `x`: In pixels from the left edge of the image, which it can lie outside of.
    # `y`: In pixels from the top edge of the image, which it can lie outside of.
    Landmark = Data.define(:x, :y) do
      def self.from_json(json) = new(x: json[:x], y: json[:y])
    end
    # A face found in an image.
    # `landmarks`: The five of the face, in order: the subject's right eye, left eye, nose tip, right mouth corner and left mouth corner.
    # `score`: From 0 to 1.
    Face = Data.define(:box, :landmarks, :score) do
      def self.from_json(json) = new(box: json[:box], landmarks: json[:landmarks].map { |v| Landmark.from_json(v) }, score: json[:score])
    end
    # `faces`: The faces found, by descending score.
    Content = Data.define(:faces) do
      def self.from_json(json) = new(faces: json[:faces].map { |v| Face.from_json(v) })
    end
  end

  class Image < Output
    attr_reader :width
    attr_reader :height

    def initialize(output, moves)
      super
      @width = output[:width]
      @height = output[:height]
    end
  end

  # `Intrinsics` as JSON.
  class Intrinsics < JsonOutput
    # `matrix`: The 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5).
    Content = Data.define(:matrix) do
      def self.from_json(json) = new(matrix: json[:matrix])
    end
  end

  # `Poses` as JSON.
  class Poses < JsonOutput
    # A point of a body.
    # `x`: In pixels from the left edge of the image, which it can lie outside of.
    # `y`: In pixels from the top edge of the image, which it can lie outside of.
    # `score`: How sure the model is of the point. At 0 or below, `x` and `y` have no meaning.
    Keypoint = Data.define(:x, :y, :score) do
      def self.from_json(json) = new(x: json[:x], y: json[:y], score: json[:score])
    end
    # A person in an image.
    # `keypoints`: The 133 keypoints of COCO-WholeBody in its order: 17 of the body from the nose down, 6 of the feet, 68 of the face, 21 of the left hand and 21 of the right.
    Pose = Data.define(:keypoints) do
      def self.from_json(json) = new(keypoints: json[:keypoints].map { |v| Keypoint.from_json(v) })
    end
    # `poses`: The people, in the order of `boxes`.
    Content = Data.define(:poses) do
      def self.from_json(json) = new(poses: json[:poses].map { |v| Pose.from_json(v) })
    end
  end

  # Float32 values without a header, `channels` per pixel, row by row from the top left; for video, frame after frame.
  class Raster < Output
    attr_reader :width
    attr_reader :height
    attr_reader :channels
    attr_reader :dtype
    attr_reader :byte_order
    attr_reader :layout
    # The number of frames. Present for video.
    attr_reader :count
    # Present for video.
    attr_reader :fps

    def initialize(output, moves)
      super
      @width = output[:width]
      @height = output[:height]
      @channels = output[:channels]
      @dtype = output[:dtype]
      @byte_order = output[:byteOrder]
      @layout = output[:layout]
      @count = output[:count]
      @fps = output[:fps]
    end
  end

  # `Shots` as JSON.
  class Shots < JsonOutput
    # The frames [start, end) of a video.
    Shot = Data.define(:start, :end) do
      def self.from_json(json) = new(start: json[:start], end: json[:end])
    end
    # `fps`: The frame rate of the video.
    # `shots`: The shots, in order.
    Content = Data.define(:fps, :shots) do
      def self.from_json(json) = new(fps: json[:fps], shots: json[:shots].map { |v| Shot.from_json(v) })
    end
  end

  # `Tracks` as JSON.
  class Tracks < JsonOutput
    # Where an object is in a frame of a video.
    # `frame`: 0-based.
    # `score`: From 0 to 1.
    TrackedBox = Data.define(:frame, :score, :box) do
      def self.from_json(json) = new(frame: json[:frame], score: json[:score], box: json[:box])
    end
    # An object followed through a video.
    # `label`: The name of the object's class, or the prompt that names it.
    # `boxes`: Where the object is, by frame.
    ObjectTrack = Data.define(:id, :label, :boxes) do
      def self.from_json(json) = new(id: json[:id], label: json[:label], boxes: json[:boxes].map { |v| TrackedBox.from_json(v) })
    end
    # `fps`: The frame rate of the video.
    # `tracks`: The objects, by `id`.
    Content = Data.define(:fps, :tracks) do
      def self.from_json(json) = new(fps: json[:fps], tracks: json[:tracks].map { |v| ObjectTrack.from_json(v) })
    end
  end

  # `Trajectories` as JSON.
  class Trajectories < JsonOutput
    # Where a point is in a frame of a video.
    # `x`: In pixels from the left edge of the frame, which it can lie outside of.
    # `y`: In pixels from the top edge of the frame, which it can lie outside of.
    # `visible`: Whether the point is in sight. Where it is not, its place is a guess.
    TrackedPoint = Data.define(:x, :y, :visible) do
      def self.from_json(json) = new(x: json[:x], y: json[:y], visible: json[:visible])
    end
    # Where a point goes through a video.
    # `positions`: One for each frame.
    Trajectory = Data.define(:positions) do
      def self.from_json(json) = new(positions: json[:positions].map { |v| TrackedPoint.from_json(v) })
    end
    # `fps`: The frame rate of the video.
    # `trajectories`: One for each of `points`, in its order.
    Content = Data.define(:fps, :trajectories) do
      def self.from_json(json) = new(fps: json[:fps], trajectories: json[:trajectories].map { |v| Trajectory.from_json(v) })
    end
  end

  # A `Transcript` as JSON.
  class Transcript < JsonOutput
    # `start`: Seconds from the start of the audio.
    # `end`: Seconds from the start of the audio.
    # `speaker`: The speaker's label, null when the family does not tell speakers apart.
    Span = Data.define(:text, :start, :end, :speaker) do
      def self.from_json(json) = new(text: json[:text], start: json[:start], end: json[:end], speaker: json[:speaker])
    end
    # `language`: The language's code, null when no speech was heard or the family did not identify it.
    # `spans`: The transcript's parts in order, each a word, a character, a tokenizer piece or a speaker's turn by the family and the language.
    Content = Data.define(:text, :language, :spans) do
      def self.from_json(json) = new(text: json[:text], language: json[:language], spans: json[:spans].map { |v| Span.from_json(v) })
    end
  end

  class Video < Output
    Track = Data.define(:sample_rate, :channels) do
      def self.from_json(json) = new(sample_rate: json[:sampleRate], channels: json[:channels])
    end

    # Number of frames.
    attr_reader :count
    attr_reader :width
    attr_reader :height
    attr_reader :fps
    attr_reader :audio

    def initialize(output, moves)
      super
      @count = output[:count]
      @width = output[:width]
      @height = output[:height]
      @fps = output[:fps]
      @audio = output[:audio] && Track.from_json(output[:audio])
    end
  end

  # The class of each output type.
  OUTPUT_CLASSES = {
    "audio" => Audio,
    "beats" => Beats,
    "cameras" => Cameras,
    "caption" => Caption,
    "classes" => Classes,
    "detections" => Detections,
    "embedding" => Embedding,
    "faces" => Faces,
    "image" => Image,
    "images" => Images,
    "intrinsics" => Intrinsics,
    "poses" => Poses,
    "raster" => Raster,
    "shots" => Shots,
    "tracks" => Tracks,
    "trajectories" => Trajectories,
    "transcript" => Transcript,
    "video" => Video,
  }.freeze
  private_constant :OUTPUT_CLASSES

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
    class ChatterboxAudioRevoice < Result; end
    class ChatterboxAudioSpeech < Result; end
    class CohereAsr2AudioTranscribe < Result; end
    class Cosyvoice3AudioRevoice < Result; end
    class Cosyvoice3AudioSpeech < Result; end
    class Cotracker3VideoTrack < Result; end
    class DdcolorImageColorize < Result; end
    class DepthAnything3ImageGeometry < Result; end
    class DepthAnything3VideoVideoGeometry < Result; end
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
    class Meanvc2AudioRevoice < Result; end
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
    class YunetImageDetect < Result; end
    class ZImageImageGenerate < Result; end
    class Zonos2AudioSpeech < Result; end
    class Zonos3AudioSpeech < Result; end
  end

  # The result class of each kind under the default formats, and under each key of `formats` that changes it.
  RESULTS = {
    "ace_step/audio.generate" => { default: Kinds::AceStepAudioGenerate }.freeze,
    "anima/image.generate" => { default: Kinds::AnimaImageGenerate }.freeze,
    "anyline/image.lineart" => { default: Kinds::AnylineImageLineart }.freeze,
    "beat_this/audio.beats" => { default: Kinds::BeatThisAudioBeats }.freeze,
    "ben2/image.matte" => { default: Kinds::Ben2ImageMatte }.freeze,
    "birefnet/image.matte" => { default: Kinds::BirefnetImageMatte }.freeze,
    "birefnet:matting/image.matte" => { default: Kinds::BirefnetMattingImageMatte }.freeze,
    "bs_roformer/audio.separate" => { default: Kinds::BsRoformerAudioSeparate }.freeze,
    "chatterbox/audio.revoice" => { default: Kinds::ChatterboxAudioRevoice }.freeze,
    "chatterbox/audio.speech" => { default: Kinds::ChatterboxAudioSpeech }.freeze,
    "cohere_asr2/audio.transcribe" => { default: Kinds::CohereAsr2AudioTranscribe }.freeze,
    "cosyvoice3/audio.revoice" => { default: Kinds::Cosyvoice3AudioRevoice }.freeze,
    "cosyvoice3/audio.speech" => { default: Kinds::Cosyvoice3AudioSpeech }.freeze,
    "cotracker3/video.track" => { default: Kinds::Cotracker3VideoTrack }.freeze,
    "ddcolor/image.colorize" => { default: Kinds::DdcolorImageColorize }.freeze,
    "depth_anything3/image.geometry" => { default: Kinds::DepthAnything3ImageGeometry }.freeze,
    "depth_anything3:video/video.geometry" => { default: Kinds::DepthAnything3VideoVideoGeometry }.freeze,
    "dinov2/image.embed" => { default: Kinds::Dinov2ImageEmbed }.freeze,
    "dwpose/image.pose" => { default: Kinds::DwposeImagePose }.freeze,
    "fgt/video.inpaint" => { default: Kinds::FgtVideoInpaint, frames: Kinds::FgtVideoInpaintVideoFrames, images: Kinds::FgtVideoInpaintFrames, image: Kinds::FgtVideoInpaintFrame, audio: Kinds::FgtVideoInpaintAudio }.freeze,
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
    "ltx2/video.generate" => { default: Kinds::Ltx2VideoGenerate, frames: Kinds::Ltx2VideoGenerateVideoFrames, images: Kinds::Ltx2VideoGenerateFrames, image: Kinds::Ltx2VideoGenerateFrame, audio: Kinds::Ltx2VideoGenerateAudio }.freeze,
    "ltx2:base/video.generate" => { default: Kinds::Ltx2BaseVideoGenerate, frames: Kinds::Ltx2BaseVideoGenerateVideoFrames, images: Kinds::Ltx2BaseVideoGenerateFrames, image: Kinds::Ltx2BaseVideoGenerateFrame, audio: Kinds::Ltx2BaseVideoGenerateAudio }.freeze,
    "meanvc2/audio.revoice" => { default: Kinds::Meanvc2AudioRevoice }.freeze,
    "minimax_h3/video.generate" => { default: Kinds::MinimaxH3VideoGenerate, frames: Kinds::MinimaxH3VideoGenerateVideoFrames, images: Kinds::MinimaxH3VideoGenerateFrames, image: Kinds::MinimaxH3VideoGenerateFrame, audio: Kinds::MinimaxH3VideoGenerateAudio }.freeze,
    "minimax_h3:base/video.generate" => { default: Kinds::MinimaxH3BaseVideoGenerate, frames: Kinds::MinimaxH3BaseVideoGenerateVideoFrames, images: Kinds::MinimaxH3BaseVideoGenerateFrames, image: Kinds::MinimaxH3BaseVideoGenerateFrame, audio: Kinds::MinimaxH3BaseVideoGenerateAudio }.freeze,
    "minimax_h3:ref2va/video.generate" => { default: Kinds::MinimaxH3Ref2vaVideoGenerate, frames: Kinds::MinimaxH3Ref2vaVideoGenerateVideoFrames, images: Kinds::MinimaxH3Ref2vaVideoGenerateFrames, image: Kinds::MinimaxH3Ref2vaVideoGenerateFrame, audio: Kinds::MinimaxH3Ref2vaVideoGenerateAudio }.freeze,
    "minimax_h3:ref2va_base/video.generate" => { default: Kinds::MinimaxH3Ref2vaBaseVideoGenerate, frames: Kinds::MinimaxH3Ref2vaBaseVideoGenerateVideoFrames, images: Kinds::MinimaxH3Ref2vaBaseVideoGenerateFrames, image: Kinds::MinimaxH3Ref2vaBaseVideoGenerateFrame, audio: Kinds::MinimaxH3Ref2vaBaseVideoGenerateAudio }.freeze,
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
    "relay_vsr/video.upscale" => { default: Kinds::RelayVsrVideoUpscale, frames: Kinds::RelayVsrVideoUpscaleVideoFrames, images: Kinds::RelayVsrVideoUpscaleFrames, image: Kinds::RelayVsrVideoUpscaleFrame, audio: Kinds::RelayVsrVideoUpscaleAudio }.freeze,
    "rf_detr/image.detect" => { default: Kinds::RfDetrImageDetect }.freeze,
    "rf_detr/video.track" => { default: Kinds::RfDetrVideoTrack }.freeze,
    "rife/video.interpolate" => { default: Kinds::RifeVideoInterpolate, frames: Kinds::RifeVideoInterpolateVideoFrames, images: Kinds::RifeVideoInterpolateFrames, image: Kinds::RifeVideoInterpolateFrame, audio: Kinds::RifeVideoInterpolateAudio }.freeze,
    "rtmw/image.pose" => { default: Kinds::RtmwImagePose }.freeze,
    "sam/image.segment" => { default: Kinds::SamImageSegment }.freeze,
    "sam2_1/image.segment" => { default: Kinds::Sam21ImageSegment }.freeze,
    "sam2_1/video.segment" => { default: Kinds::Sam21VideoSegment, frames: Kinds::Sam21VideoSegmentVideoFrames, images: Kinds::Sam21VideoSegmentFrames, image: Kinds::Sam21VideoSegmentFrame }.freeze,
    "sam3/image.segment" => { default: Kinds::Sam3ImageSegment }.freeze,
    "sam3_1/image.segment" => { default: Kinds::Sam31ImageSegment }.freeze,
    "sam3_1/video.segment" => { default: Kinds::Sam31VideoSegment, frames: Kinds::Sam31VideoSegmentVideoFrames, images: Kinds::Sam31VideoSegmentFrames, image: Kinds::Sam31VideoSegmentFrame }.freeze,
    "seedvr2/video.upscale" => { default: Kinds::Seedvr2VideoUpscale, frames: Kinds::Seedvr2VideoUpscaleVideoFrames, images: Kinds::Seedvr2VideoUpscaleFrames, image: Kinds::Seedvr2VideoUpscaleFrame, audio: Kinds::Seedvr2VideoUpscaleAudio }.freeze,
    "sidon/audio.enhance" => { default: Kinds::SidonAudioEnhance }.freeze,
    "siglip2/image.embed" => { default: Kinds::Siglip2ImageEmbed }.freeze,
    "siglip2/text.embed" => { default: Kinds::Siglip2TextEmbed }.freeze,
    "stable_audio/audio.generate" => { default: Kinds::StableAudioAudioGenerate }.freeze,
    "transnet2/video.shots" => { default: Kinds::Transnet2VideoShots }.freeze,
    "video_depth_anything/video.geometry" => { default: Kinds::VideoDepthAnythingVideoGeometry, frames: Kinds::VideoDepthAnythingVideoGeometryVideoFrames, images: Kinds::VideoDepthAnythingVideoGeometryFrames, image: Kinds::VideoDepthAnythingVideoGeometryFrame, raster: Kinds::VideoDepthAnythingVideoGeometryRaster }.freeze,
    "video_depth_anything:metric/video.geometry" => { default: Kinds::VideoDepthAnythingMetricVideoGeometry, frames: Kinds::VideoDepthAnythingMetricVideoGeometryVideoFrames, images: Kinds::VideoDepthAnythingMetricVideoGeometryFrames, image: Kinds::VideoDepthAnythingMetricVideoGeometryFrame, raster: Kinds::VideoDepthAnythingMetricVideoGeometryRaster }.freeze,
    "videomae/video.classify" => { default: Kinds::VideomaeVideoClassify }.freeze,
    "videoprism/text.embed" => { default: Kinds::VideoprismTextEmbed }.freeze,
    "videoprism/video.embed" => { default: Kinds::VideoprismVideoEmbed }.freeze,
    "vitmatte/image.matte" => { default: Kinds::VitmatteImageMatte }.freeze,
    "voice_isolator/audio.enhance" => { default: Kinds::VoiceIsolatorAudioEnhance }.freeze,
    "voxcpm2/audio.speech" => { default: Kinds::Voxcpm2AudioSpeech }.freeze,
    "yue2/audio.generate" => { default: Kinds::Yue2AudioGenerate }.freeze,
    "yunet/image.detect" => { default: Kinds::YunetImageDetect }.freeze,
    "z_image/image.generate" => { default: Kinds::ZImageImageGenerate }.freeze,
    "zonos2/audio.speech" => { default: Kinds::Zonos2AudioSpeech }.freeze,
    "zonos3/audio.speech" => { default: Kinds::Zonos3AudioSpeech }.freeze,
  }.freeze
end
