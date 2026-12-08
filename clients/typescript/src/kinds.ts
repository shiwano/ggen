// Generated from openapi.json by scripts/generate.ts.
import type { components } from "./openapi.ts";
import type { GGenAudio, GGenImage, GGenImages, GGenVideo } from "./outputs.ts";

type S = components["schemas"];

export interface GGenKinds {
  "ace_step/audio.generate": {
    request: S["AceStepAudioGenerateRequest"];
    outputs: { audio: GGenAudio };
    frameOutputs: never;
  };
  "anima/image.generate": {
    request: S["AnimaImageGenerateRequest"];
    outputs: { image: GGenImage };
    frameOutputs: never;
  };
  "fibo2/image.edit": {
    request: S["Fibo2ImageEditRequest"];
    outputs: { image: GGenImage };
    frameOutputs: never;
  };
  "fibo2/image.generate": {
    request: S["Fibo2ImageGenerateRequest"];
    outputs: { image: GGenImage };
    frameOutputs: never;
  };
  "fish_drama3/audio.speech": {
    request: S["FishDrama3AudioSpeechRequest"];
    outputs: { audio: GGenAudio };
    frameOutputs: never;
  };
  "flux3/image.edit": {
    request: S["Flux3ImageEditRequest"];
    outputs: { image: GGenImage };
    frameOutputs: never;
  };
  "flux3/image.generate": {
    request: S["Flux3ImageGenerateRequest"];
    outputs: { image: GGenImage };
    frameOutputs: never;
  };
  "ideogram4/image.generate": {
    request: S["Ideogram4ImageGenerateRequest"];
    outputs: { image: GGenImage };
    frameOutputs: never;
  };
  "irodori_tts/audio.speech": {
    request: S["IrodoriTtsAudioSpeechRequest"];
    outputs: { audio: GGenAudio };
    frameOutputs: never;
  };
  "kandinsky_imagesr/image.upscale": {
    request: S["KandinskyImagesrImageUpscaleRequest"];
    outputs: { image: GGenImage };
    frameOutputs: never;
  };
  "krea2/image.generate": {
    request: S["Krea2ImageGenerateRequest"];
    outputs: { image: GGenImage };
    frameOutputs: never;
  };
  "ltx2/video.generate": {
    request: S["Ltx2VideoGenerateRequest"];
    outputs: { video: GGenVideo };
    frameOutputs: { audio: GGenAudio; frames: GGenImages };
  };
  "minimax_h3_fl2va/video.generate": {
    request: S["MinimaxH3Fl2vaVideoGenerateRequest"];
    outputs: { video: GGenVideo };
    frameOutputs: { audio: GGenAudio; frames: GGenImages };
  };
  "minimax_h3_image/image.edit": {
    request: S["MinimaxH3ImageImageEditRequest"];
    outputs: { image: GGenImage };
    frameOutputs: never;
  };
  "minimax_h3_ref2va/audio.generate": {
    request: S["MinimaxH3Ref2vaAudioGenerateRequest"];
    outputs: { audio: GGenAudio };
    frameOutputs: never;
  };
  "minimax_h3_ref2va/image.generate": {
    request: S["MinimaxH3Ref2vaImageGenerateRequest"];
    outputs: { image: GGenImage };
    frameOutputs: never;
  };
  "minimax_h3_ref2va/video.generate": {
    request: S["MinimaxH3Ref2vaVideoGenerateRequest"];
    outputs: { video: GGenVideo };
    frameOutputs: { audio: GGenAudio; frames: GGenImages };
  };
  "minimax_music3/audio.generate": {
    request: S["MinimaxMusic3AudioGenerateRequest"];
    outputs: { audio: GGenAudio };
    frameOutputs: never;
  };
  "moss_image/image.generate": {
    request: S["MossImageImageGenerateRequest"];
    outputs: { image: GGenImage };
    frameOutputs: never;
  };
  "moss_soundeffect/audio.generate": {
    request: S["MossSoundeffectAudioGenerateRequest"];
    outputs: { audio: GGenAudio };
    frameOutputs: never;
  };
  "qwen3_tts/audio.speech": {
    request: S["Qwen3TtsAudioSpeechRequest"];
    outputs: { audio: GGenAudio };
    frameOutputs: never;
  };
  "qwen3_tts_design/audio.speech": {
    request: S["Qwen3TtsDesignAudioSpeechRequest"];
    outputs: { audio: GGenAudio };
    frameOutputs: never;
  };
  "qwen_image/image.edit": {
    request: S["QwenImageImageEditRequest"];
    outputs: { image: GGenImage };
    frameOutputs: never;
  };
  "qwen_image/image.generate": {
    request: S["QwenImageImageGenerateRequest"];
    outputs: { image: GGenImage };
    frameOutputs: never;
  };
  "relay_vsr/video.upscale": {
    request: S["RelayVsrVideoUpscaleRequest"];
    outputs: { video: GGenVideo };
    frameOutputs: { audio?: GGenAudio; frames: GGenImages };
  };
  "seedvr2/video.upscale": {
    request: S["Seedvr2VideoUpscaleRequest"];
    outputs: { video: GGenVideo };
    frameOutputs: { audio?: GGenAudio; frames: GGenImages };
  };
  "stable_audio/audio.generate": {
    request: S["StableAudioAudioGenerateRequest"];
    outputs: { audio: GGenAudio };
    frameOutputs: never;
  };
  "voxcpm2/audio.speech": {
    request: S["Voxcpm2AudioSpeechRequest"];
    outputs: { audio: GGenAudio };
    frameOutputs: never;
  };
  "yue2/audio.generate": {
    request: S["Yue2AudioGenerateRequest"];
    outputs: { audio: GGenAudio };
    frameOutputs: never;
  };
  "z_image/image.generate": {
    request: S["ZImageImageGenerateRequest"];
    outputs: { image: GGenImage };
    frameOutputs: never;
  };
  "zonos2/audio.speech": {
    request: S["Zonos2AudioSpeechRequest"];
    outputs: { audio: GGenAudio };
    frameOutputs: never;
  };
  "zonos3/audio.speech": {
    request: S["Zonos3AudioSpeechRequest"];
    outputs: { audio: GGenAudio };
    frameOutputs: never;
  };
}

export const mediaInputs: Readonly<Record<string, readonly string[]>> = {
  "ace_step/audio.generate": [],
  "anima/image.generate": [],
  "fibo2/image.edit": ["images"],
  "fibo2/image.generate": [],
  "fish_drama3/audio.speech": ["audios"],
  "flux3/image.edit": ["images"],
  "flux3/image.generate": [],
  "ideogram4/image.generate": [],
  "irodori_tts/audio.speech": ["audios"],
  "kandinsky_imagesr/image.upscale": ["images"],
  "krea2/image.generate": [],
  "ltx2/video.generate": ["images"],
  "minimax_h3_fl2va/video.generate": ["images"],
  "minimax_h3_image/image.edit": ["images"],
  "minimax_h3_ref2va/audio.generate": ["audios", "images"],
  "minimax_h3_ref2va/image.generate": ["images"],
  "minimax_h3_ref2va/video.generate": ["audios", "guideAudios", "guideImages", "images", "videos"],
  "minimax_music3/audio.generate": [],
  "moss_image/image.generate": [],
  "moss_soundeffect/audio.generate": [],
  "qwen3_tts/audio.speech": ["audios"],
  "qwen3_tts_design/audio.speech": [],
  "qwen_image/image.edit": ["images"],
  "qwen_image/image.generate": [],
  "relay_vsr/video.upscale": ["videos"],
  "seedvr2/video.upscale": ["videos"],
  "stable_audio/audio.generate": [],
  "voxcpm2/audio.speech": ["audios"],
  "yue2/audio.generate": [],
  "z_image/image.generate": [],
  "zonos2/audio.speech": ["audios"],
  "zonos3/audio.speech": ["audios"],
};
