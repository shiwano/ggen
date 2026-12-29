// Generated from openapi.json by scripts/generate.cpp.
#include "session.hpp"

namespace ggen::detail {

namespace {

const std::map<std::string, std::vector<std::string>, std::less<>> MEDIA_INPUTS{
    {"ace_step/audio.generate", {}},
    {"anima/image.generate", {}},
    {"anyline/image.lineart", {"images"}},
    {"beat_this/audio.beats", {"audios"}},
    {"ben2/image.matte", {"images"}},
    {"birefnet/image.matte", {"images"}},
    {"birefnet:matting/image.matte", {"images"}},
    {"bs_roformer/audio.separate", {"audios"}},
    {"cohere_asr2/audio.transcribe", {"audios"}},
    {"ddcolor/image.colorize", {"images"}},
    {"depth_anything3/image.geometry", {"images"}},
    {"dinov2/image.embed", {"images"}},
    {"dwpose/image.pose", {"images"}},
    {"fgt/video.inpaint", {"masks", "videos"}},
    {"fibo2/image.edit", {"images"}},
    {"fibo2/image.generate", {}},
    {"fish_drama3/audio.speech", {"previousTakes", "references"}},
    {"flux3/image.edit", {"images"}},
    {"flux3/image.generate", {}},
    {"htdemucs/audio.separate", {"audios"}},
    {"ideogram4/image.generate", {}},
    {"irodori_tts/audio.speech", {"references"}},
    {"kandinsky_imagesr/image.upscale", {"images"}},
    {"krea2/image.generate", {}},
    {"lama/image.inpaint", {"images", "masks"}},
    {"ltx2/video.generate", {"images"}},
    {"ltx2:base/video.generate", {"images"}},
    {"minimax_h3/video.generate", {"images"}},
    {"minimax_h3:base/video.generate", {"images"}},
    {"minimax_h3:ref2va/video.generate", {"audios", "guideAudios", "guideImages", "images", "videos"}},
    {"minimax_h3:ref2va_base/video.generate", {"audios", "guideAudios", "guideImages", "images", "videos"}},
    {"minimax_h3_image/image.edit", {"images"}},
    {"minimax_music3/audio.generate", {}},
    {"moge2/image.geometry", {"images"}},
    {"moge3/image.geometry", {"images"}},
    {"moss_image/image.generate", {}},
    {"moss_soundeffect/audio.generate", {}},
    {"moss_transcribe_diarize/audio.transcribe", {"audios"}},
    {"nafnet/image.enhance", {"images"}},
    {"nafnet:deblur/image.enhance", {"images"}},
    {"qwen3_asr/audio.transcribe", {"audios"}},
    {"qwen3_tts/audio.speech", {"references"}},
    {"qwen3_tts:voicedesign/audio.speech", {}},
    {"qwen_image2_1/image.edit", {"images"}},
    {"qwen_image2_1/image.generate", {}},
    {"real_cugan/image.upscale", {"images"}},
    {"realesrgan/image.upscale", {"images"}},
    {"realesrgan:animevideov3/image.upscale", {"images"}},
    {"relay_vsr/video.upscale", {"videos"}},
    {"rf_detr/image.detect", {"images"}},
    {"rf_detr/video.track", {"videos"}},
    {"rife/video.interpolate", {"videos"}},
    {"rtmw/image.pose", {"images"}},
    {"sam/image.segment", {"images"}},
    {"sam2_1/image.segment", {"images"}},
    {"sam2_1/video.segment", {"videos"}},
    {"sam3/image.segment", {"images"}},
    {"sam3_1/image.segment", {"images"}},
    {"sam3_1/video.segment", {"videos"}},
    {"seedvr2/video.upscale", {"videos"}},
    {"sidon/audio.enhance", {"audios"}},
    {"siglip2/image.embed", {"images"}},
    {"siglip2/text.embed", {}},
    {"stable_audio/audio.generate", {}},
    {"transnet2/video.shots", {"videos"}},
    {"video_depth_anything/video.geometry", {"videos"}},
    {"video_depth_anything:metric/video.geometry", {"videos"}},
    {"videoprism/text.embed", {}},
    {"videoprism/video.embed", {"videos"}},
    {"vitmatte/image.matte", {"images", "masks"}},
    {"voice_isolator/audio.enhance", {"audios"}},
    {"voxcpm2/audio.speech", {"references"}},
    {"yue2/audio.generate", {}},
    {"z_image/image.generate", {}},
    {"zonos2/audio.speech", {"references"}},
    {"zonos3/audio.speech", {"references"}},
};

}  // namespace

const std::vector<std::string>* media_inputs(std::string_view kind) {
  auto found = MEDIA_INPUTS.find(kind);
  return found == MEDIA_INPUTS.end() ? nullptr : &found->second;
}

}  // namespace ggen::detail
