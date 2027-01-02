// Generated from openapi.json by scripts/generate.ts.
import type { components } from "./openapi.ts";
import {
  GGenAudio,
  GGenBeats,
  GGenCameras,
  GGenCaption,
  GGenClasses,
  GGenDetections,
  GGenEmbedding,
  GGenFaces,
  GGenImage,
  GGenImages,
  GGenIntrinsics,
  GGenPoses,
  GGenRaster,
  GGenShots,
  GGenTracks,
  GGenTrajectories,
  GGenTranscript,
  GGenVideo,
} from "./outputs.ts";

type S = components["schemas"];

export interface GGenKinds {
  "ace_step/audio.generate": {
    request: S["AceStepAudioGenerateRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "anima/image.generate": {
    request: S["AnimaImageGenerateRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "anyline/image.lineart": {
    request: S["AnylineImageLineartRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "beat_this/audio.beats": {
    request: S["BeatThisAudioBeatsRequest"];
    outputs: { beats: GGenBeats };
    formatOutputs: {};
  };
  "ben2/image.matte": {
    request: S["Ben2ImageMatteRequest"];
    outputs: { image: GGenImage; mask: GGenImage };
    formatOutputs: {};
  };
  "birefnet/image.matte": {
    request: S["BirefnetImageMatteRequest"];
    outputs: { image: GGenImage; mask: GGenImage };
    formatOutputs: {};
  };
  "birefnet:matting/image.matte": {
    request: S["BirefnetMattingImageMatteRequest"];
    outputs: { image: GGenImage; mask: GGenImage };
    formatOutputs: {};
  };
  "bs_roformer/audio.separate": {
    request: S["BsRoformerAudioSeparateRequest"];
    outputs: { instrumental: GGenAudio; vocals: GGenAudio };
    formatOutputs: {};
  };
  "chatterbox/audio.revoice": {
    request: S["ChatterboxAudioRevoiceRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "chatterbox/audio.speech": {
    request: S["ChatterboxAudioSpeechRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "cohere_asr2/audio.transcribe": {
    request: S["CohereAsr2AudioTranscribeRequest"];
    outputs: { transcript: GGenTranscript };
    formatOutputs: {};
  };
  "cosyvoice3/audio.revoice": {
    request: S["Cosyvoice3AudioRevoiceRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "cosyvoice3/audio.speech": {
    request: S["Cosyvoice3AudioSpeechRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "cotracker3/video.track": {
    request: S["Cotracker3VideoTrackRequest"];
    outputs: { trajectories: GGenTrajectories };
    formatOutputs: {};
  };
  "ddcolor/image.colorize": {
    request: S["DdcolorImageColorizeRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "depth_anything3/image.geometry": {
    request: S["DepthAnything3ImageGeometryRequest"];
    outputs: {
      confidence: GGenRaster;
      depth: GGenRaster;
      intrinsics: GGenIntrinsics;
      points: GGenRaster;
    };
    formatOutputs: {};
  };
  "depth_anything3:video/video.geometry": {
    request: S["DepthAnything3VideoVideoGeometryRequest"];
    outputs: { cameras: GGenCameras; depth: GGenRaster; points: GGenRaster };
    formatOutputs: {};
  };
  "dinov2/image.embed": {
    request: S["Dinov2ImageEmbedRequest"];
    outputs: { embedding: GGenEmbedding };
    formatOutputs: {};
  };
  "dwpose/image.pose": {
    request: S["DwposeImagePoseRequest"];
    outputs: { image: GGenImage; poses: GGenPoses };
    formatOutputs: {};
  };
  "fgt/video.inpaint": {
    request: S["FgtVideoInpaintRequest"];
    outputs: { video: GGenVideo };
    formatOutputs: {
      VideoFrames: { frames: GGenImages; video: GGenVideo };
      Frames: { frames: GGenImages };
      Frame: { image: GGenImage };
      Audio: { audio?: GGenAudio };
    };
  };
  "fibo2/image.edit": {
    request: S["Fibo2ImageEditRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "fibo2/image.generate": {
    request: S["Fibo2ImageGenerateRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "fish_drama3/audio.speech": {
    request: S["FishDrama3AudioSpeechRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "flux3/image.edit": {
    request: S["Flux3ImageEditRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "flux3/image.generate": {
    request: S["Flux3ImageGenerateRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "git/image.caption": {
    request: S["GitImageCaptionRequest"];
    outputs: { caption: GGenCaption };
    formatOutputs: {};
  };
  "git:vatex/video.caption": {
    request: S["GitVatexVideoCaptionRequest"];
    outputs: { caption: GGenCaption };
    formatOutputs: {};
  };
  "htdemucs/audio.separate": {
    request: S["HtdemucsAudioSeparateRequest"];
    outputs: { bass: GGenAudio; drums: GGenAudio; other: GGenAudio; vocals: GGenAudio };
    formatOutputs: {};
  };
  "ideogram4/image.generate": {
    request: S["Ideogram4ImageGenerateRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "irodori_tts/audio.speech": {
    request: S["IrodoriTtsAudioSpeechRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "kandinsky_imagesr/image.upscale": {
    request: S["KandinskyImagesrImageUpscaleRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "krea2/image.generate": {
    request: S["Krea2ImageGenerateRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "lama/image.inpaint": {
    request: S["LamaImageInpaintRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "ltx2/video.generate": {
    request: S["Ltx2VideoGenerateRequest"];
    outputs: { video: GGenVideo };
    formatOutputs: {
      VideoFrames: { frames: GGenImages; video: GGenVideo };
      Frames: { frames: GGenImages };
      Frame: { image: GGenImage };
      Audio: { audio: GGenAudio };
    };
  };
  "ltx2:base/video.generate": {
    request: S["Ltx2BaseVideoGenerateRequest"];
    outputs: { video: GGenVideo };
    formatOutputs: {
      VideoFrames: { frames: GGenImages; video: GGenVideo };
      Frames: { frames: GGenImages };
      Frame: { image: GGenImage };
      Audio: { audio: GGenAudio };
    };
  };
  "meanvc2/audio.revoice": {
    request: S["Meanvc2AudioRevoiceRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "minimax_h3/video.generate": {
    request: S["MinimaxH3VideoGenerateRequest"];
    outputs: { video: GGenVideo };
    formatOutputs: {
      VideoFrames: { frames: GGenImages; video: GGenVideo };
      Frames: { frames: GGenImages };
      Frame: { image: GGenImage };
      Audio: { audio: GGenAudio };
    };
  };
  "minimax_h3:base/video.generate": {
    request: S["MinimaxH3BaseVideoGenerateRequest"];
    outputs: { video: GGenVideo };
    formatOutputs: {
      VideoFrames: { frames: GGenImages; video: GGenVideo };
      Frames: { frames: GGenImages };
      Frame: { image: GGenImage };
      Audio: { audio: GGenAudio };
    };
  };
  "minimax_h3:ref2va/video.generate": {
    request: S["MinimaxH3Ref2vaVideoGenerateRequest"];
    outputs: { video: GGenVideo };
    formatOutputs: {
      VideoFrames: { frames: GGenImages; video: GGenVideo };
      Frames: { frames: GGenImages };
      Frame: { image: GGenImage };
      Audio: { audio: GGenAudio };
    };
  };
  "minimax_h3:ref2va_base/video.generate": {
    request: S["MinimaxH3Ref2vaBaseVideoGenerateRequest"];
    outputs: { video: GGenVideo };
    formatOutputs: {
      VideoFrames: { frames: GGenImages; video: GGenVideo };
      Frames: { frames: GGenImages };
      Frame: { image: GGenImage };
      Audio: { audio: GGenAudio };
    };
  };
  "minimax_h3_image/image.edit": {
    request: S["MinimaxH3ImageImageEditRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "minimax_music3/audio.generate": {
    request: S["MinimaxMusic3AudioGenerateRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "moge2/image.geometry": {
    request: S["Moge2ImageGeometryRequest"];
    outputs: {
      depth: GGenRaster;
      intrinsics: GGenIntrinsics;
      mask: GGenImage;
      normal: GGenRaster;
      points: GGenRaster;
    };
    formatOutputs: {};
  };
  "moge3/image.geometry": {
    request: S["Moge3ImageGeometryRequest"];
    outputs: {
      depth: GGenRaster;
      intrinsics: GGenIntrinsics;
      mask: GGenImage;
      normal: GGenRaster;
      points: GGenRaster;
    };
    formatOutputs: {};
  };
  "moss_image/image.generate": {
    request: S["MossImageImageGenerateRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "moss_soundeffect/audio.generate": {
    request: S["MossSoundeffectAudioGenerateRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "moss_transcribe_diarize/audio.transcribe": {
    request: S["MossTranscribeDiarizeAudioTranscribeRequest"];
    outputs: { transcript: GGenTranscript };
    formatOutputs: {};
  };
  "nafnet/image.enhance": {
    request: S["NafnetImageEnhanceRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "nafnet:deblur/image.enhance": {
    request: S["NafnetDeblurImageEnhanceRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "qwen3_asr/audio.transcribe": {
    request: S["Qwen3AsrAudioTranscribeRequest"];
    outputs: { transcript: GGenTranscript };
    formatOutputs: {};
  };
  "qwen3_tts/audio.speech": {
    request: S["Qwen3TtsAudioSpeechRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "qwen3_tts:voicedesign/audio.speech": {
    request: S["Qwen3TtsVoicedesignAudioSpeechRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "qwen_image2_1/image.edit": {
    request: S["QwenImage21ImageEditRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "qwen_image2_1/image.generate": {
    request: S["QwenImage21ImageGenerateRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "real_cugan/image.upscale": {
    request: S["RealCuganImageUpscaleRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "realesrgan/image.upscale": {
    request: S["RealesrganImageUpscaleRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "realesrgan:animevideov3/image.upscale": {
    request: S["RealesrganAnimevideov3ImageUpscaleRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "relay_vsr/video.upscale": {
    request: S["RelayVsrVideoUpscaleRequest"];
    outputs: { video: GGenVideo };
    formatOutputs: {
      VideoFrames: { frames: GGenImages; video: GGenVideo };
      Frames: { frames: GGenImages };
      Frame: { image: GGenImage };
      Audio: { audio?: GGenAudio };
    };
  };
  "rf_detr/image.detect": {
    request: S["RfDetrImageDetectRequest"];
    outputs: { detections: GGenDetections };
    formatOutputs: {};
  };
  "rf_detr/video.track": {
    request: S["RfDetrVideoTrackRequest"];
    outputs: { tracks: GGenTracks };
    formatOutputs: {};
  };
  "rife/video.interpolate": {
    request: S["RifeVideoInterpolateRequest"];
    outputs: { video: GGenVideo };
    formatOutputs: {
      VideoFrames: { frames: GGenImages; video: GGenVideo };
      Frames: { frames: GGenImages };
      Frame: { image: GGenImage };
      Audio: { audio?: GGenAudio };
    };
  };
  "rtmw/image.pose": {
    request: S["RtmwImagePoseRequest"];
    outputs: { image: GGenImage; poses: GGenPoses };
    formatOutputs: {};
  };
  "sam/image.segment": {
    request: S["SamImageSegmentRequest"];
    outputs: { mask: GGenImage };
    formatOutputs: {};
  };
  "sam2_1/image.segment": {
    request: S["Sam21ImageSegmentRequest"];
    outputs: { mask: GGenImage };
    formatOutputs: {};
  };
  "sam2_1/video.segment": {
    request: S["Sam21VideoSegmentRequest"];
    outputs: { video: GGenVideo };
    formatOutputs: {
      VideoFrames: { frames: GGenImages; video: GGenVideo };
      Frames: { frames: GGenImages };
      Frame: { image: GGenImage };
    };
  };
  "sam3/image.segment": {
    request: S["Sam3ImageSegmentRequest"];
    outputs: { detections: GGenDetections; masks?: GGenImages };
    formatOutputs: {};
  };
  "sam3_1/image.segment": {
    request: S["Sam31ImageSegmentRequest"];
    outputs: { detections: GGenDetections; masks?: GGenImages };
    formatOutputs: {};
  };
  "sam3_1/video.segment": {
    request: S["Sam31VideoSegmentRequest"];
    outputs: { tracks: GGenTracks; video: GGenVideo };
    formatOutputs: {
      VideoFrames: { frames: GGenImages; tracks: GGenTracks; video: GGenVideo };
      Frames: { frames: GGenImages; tracks: GGenTracks };
      Frame: { image: GGenImage; tracks: GGenTracks };
    };
  };
  "seedvr2/video.upscale": {
    request: S["Seedvr2VideoUpscaleRequest"];
    outputs: { video: GGenVideo };
    formatOutputs: {
      VideoFrames: { frames: GGenImages; video: GGenVideo };
      Frames: { frames: GGenImages };
      Frame: { image: GGenImage };
      Audio: { audio?: GGenAudio };
    };
  };
  "sidon/audio.enhance": {
    request: S["SidonAudioEnhanceRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "siglip2/image.embed": {
    request: S["Siglip2ImageEmbedRequest"];
    outputs: { embedding: GGenEmbedding };
    formatOutputs: {};
  };
  "siglip2/text.embed": {
    request: S["Siglip2TextEmbedRequest"];
    outputs: { embedding: GGenEmbedding };
    formatOutputs: {};
  };
  "stable_audio/audio.generate": {
    request: S["StableAudioAudioGenerateRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "transnet2/video.shots": {
    request: S["Transnet2VideoShotsRequest"];
    outputs: { shots: GGenShots };
    formatOutputs: {};
  };
  "video_depth_anything/video.geometry": {
    request: S["VideoDepthAnythingVideoGeometryRequest"];
    outputs: { video: GGenVideo };
    formatOutputs: {
      VideoFrames: { frames: GGenImages; video: GGenVideo };
      Frames: { frames: GGenImages };
      Frame: { image: GGenImage };
      Raster: { depth: GGenRaster };
    };
  };
  "video_depth_anything:metric/video.geometry": {
    request: S["VideoDepthAnythingMetricVideoGeometryRequest"];
    outputs: { video: GGenVideo };
    formatOutputs: {
      VideoFrames: { frames: GGenImages; video: GGenVideo };
      Frames: { frames: GGenImages };
      Frame: { image: GGenImage };
      Raster: { depth: GGenRaster };
    };
  };
  "videomae/video.classify": {
    request: S["VideomaeVideoClassifyRequest"];
    outputs: { classes: GGenClasses };
    formatOutputs: {};
  };
  "videoprism/text.embed": {
    request: S["VideoprismTextEmbedRequest"];
    outputs: { embedding: GGenEmbedding };
    formatOutputs: {};
  };
  "videoprism/video.embed": {
    request: S["VideoprismVideoEmbedRequest"];
    outputs: { embedding: GGenEmbedding };
    formatOutputs: {};
  };
  "vitmatte/image.matte": {
    request: S["VitmatteImageMatteRequest"];
    outputs: { image: GGenImage; mask: GGenImage };
    formatOutputs: {};
  };
  "voice_isolator/audio.enhance": {
    request: S["VoiceIsolatorAudioEnhanceRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "voxcpm2/audio.speech": {
    request: S["Voxcpm2AudioSpeechRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "yue2/audio.generate": {
    request: S["Yue2AudioGenerateRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "yunet/image.detect": {
    request: S["YunetImageDetectRequest"];
    outputs: { faces: GGenFaces };
    formatOutputs: {};
  };
  "z_image/image.generate": {
    request: S["ZImageImageGenerateRequest"];
    outputs: { image: GGenImage };
    formatOutputs: {};
  };
  "zonos2/audio.speech": {
    request: S["Zonos2AudioSpeechRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
  "zonos3/audio.speech": {
    request: S["Zonos3AudioSpeechRequest"];
    outputs: { audio: GGenAudio };
    formatOutputs: {};
  };
}

export const mediaInputs: Readonly<Record<string, readonly string[]>> = {
  "ace_step/audio.generate": [],
  "anima/image.generate": [],
  "anyline/image.lineart": ["images"],
  "beat_this/audio.beats": ["audios"],
  "ben2/image.matte": ["images"],
  "birefnet/image.matte": ["images"],
  "birefnet:matting/image.matte": ["images"],
  "bs_roformer/audio.separate": ["audios"],
  "chatterbox/audio.revoice": ["audios", "references"],
  "chatterbox/audio.speech": ["references"],
  "cohere_asr2/audio.transcribe": ["audios"],
  "cosyvoice3/audio.revoice": ["audios", "references"],
  "cosyvoice3/audio.speech": ["references"],
  "cotracker3/video.track": ["videos"],
  "ddcolor/image.colorize": ["images"],
  "depth_anything3/image.geometry": ["images"],
  "depth_anything3:video/video.geometry": ["videos"],
  "dinov2/image.embed": ["images"],
  "dwpose/image.pose": ["images"],
  "fgt/video.inpaint": ["masks", "videos"],
  "fibo2/image.edit": ["images"],
  "fibo2/image.generate": [],
  "fish_drama3/audio.speech": ["previousTakes", "references"],
  "flux3/image.edit": ["images"],
  "flux3/image.generate": [],
  "git/image.caption": ["images"],
  "git:vatex/video.caption": ["videos"],
  "htdemucs/audio.separate": ["audios"],
  "ideogram4/image.generate": [],
  "irodori_tts/audio.speech": ["references"],
  "kandinsky_imagesr/image.upscale": ["images"],
  "krea2/image.generate": [],
  "lama/image.inpaint": ["images", "masks"],
  "ltx2/video.generate": ["images"],
  "ltx2:base/video.generate": ["images"],
  "meanvc2/audio.revoice": ["audios", "references"],
  "minimax_h3/video.generate": ["images"],
  "minimax_h3:base/video.generate": ["images"],
  "minimax_h3:ref2va/video.generate": ["audios", "guideAudios", "guideImages", "images", "videos"],
  "minimax_h3:ref2va_base/video.generate": [
    "audios",
    "guideAudios",
    "guideImages",
    "images",
    "videos",
  ],
  "minimax_h3_image/image.edit": ["images"],
  "minimax_music3/audio.generate": [],
  "moge2/image.geometry": ["images"],
  "moge3/image.geometry": ["images"],
  "moss_image/image.generate": [],
  "moss_soundeffect/audio.generate": [],
  "moss_transcribe_diarize/audio.transcribe": ["audios"],
  "nafnet/image.enhance": ["images"],
  "nafnet:deblur/image.enhance": ["images"],
  "qwen3_asr/audio.transcribe": ["audios"],
  "qwen3_tts/audio.speech": ["references"],
  "qwen3_tts:voicedesign/audio.speech": [],
  "qwen_image2_1/image.edit": ["images"],
  "qwen_image2_1/image.generate": [],
  "real_cugan/image.upscale": ["images"],
  "realesrgan/image.upscale": ["images"],
  "realesrgan:animevideov3/image.upscale": ["images"],
  "relay_vsr/video.upscale": ["videos"],
  "rf_detr/image.detect": ["images"],
  "rf_detr/video.track": ["videos"],
  "rife/video.interpolate": ["videos"],
  "rtmw/image.pose": ["images"],
  "sam/image.segment": ["images"],
  "sam2_1/image.segment": ["images"],
  "sam2_1/video.segment": ["videos"],
  "sam3/image.segment": ["images"],
  "sam3_1/image.segment": ["images"],
  "sam3_1/video.segment": ["videos"],
  "seedvr2/video.upscale": ["videos"],
  "sidon/audio.enhance": ["audios"],
  "siglip2/image.embed": ["images"],
  "siglip2/text.embed": [],
  "stable_audio/audio.generate": [],
  "transnet2/video.shots": ["videos"],
  "video_depth_anything/video.geometry": ["videos"],
  "video_depth_anything:metric/video.geometry": ["videos"],
  "videomae/video.classify": ["videos"],
  "videoprism/text.embed": [],
  "videoprism/video.embed": ["videos"],
  "vitmatte/image.matte": ["images", "masks"],
  "voice_isolator/audio.enhance": ["audios"],
  "voxcpm2/audio.speech": ["references"],
  "yue2/audio.generate": [],
  "yunet/image.detect": ["images"],
  "z_image/image.generate": [],
  "zonos2/audio.speech": ["references"],
  "zonos3/audio.speech": ["references"],
};

export const outputClasses = {
  audio: GGenAudio,
  beats: GGenBeats,
  cameras: GGenCameras,
  caption: GGenCaption,
  classes: GGenClasses,
  detections: GGenDetections,
  embedding: GGenEmbedding,
  faces: GGenFaces,
  image: GGenImage,
  images: GGenImages,
  intrinsics: GGenIntrinsics,
  poses: GGenPoses,
  raster: GGenRaster,
  shots: GGenShots,
  tracks: GGenTracks,
  trajectories: GGenTrajectories,
  transcript: GGenTranscript,
  video: GGenVideo,
};
