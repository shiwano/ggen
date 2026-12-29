// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.Map;

final class Kinds {
  /** The input keys of each kind that hold files. */
  static final Map<String, List<String>> MEDIA_INPUTS =
      Map.ofEntries(
          Map.entry("ace_step/audio.generate", List.of()),
          Map.entry("anima/image.generate", List.of()),
          Map.entry("anyline/image.lineart", List.of("images")),
          Map.entry("beat_this/audio.beats", List.of("audios")),
          Map.entry("ben2/image.matte", List.of("images")),
          Map.entry("birefnet/image.matte", List.of("images")),
          Map.entry("birefnet:matting/image.matte", List.of("images")),
          Map.entry("bs_roformer/audio.separate", List.of("audios")),
          Map.entry("cohere_asr2/audio.transcribe", List.of("audios")),
          Map.entry("depth_anything3/image.geometry", List.of("images")),
          Map.entry("dinov2/image.embed", List.of("images")),
          Map.entry("fgt/video.inpaint", List.of("masks", "videos")),
          Map.entry("fibo2/image.edit", List.of("images")),
          Map.entry("fibo2/image.generate", List.of()),
          Map.entry("fish_drama3/audio.speech", List.of("previousTakes", "references")),
          Map.entry("flux3/image.edit", List.of("images")),
          Map.entry("flux3/image.generate", List.of()),
          Map.entry("htdemucs/audio.separate", List.of("audios")),
          Map.entry("ideogram4/image.generate", List.of()),
          Map.entry("irodori_tts/audio.speech", List.of("references")),
          Map.entry("kandinsky_imagesr/image.upscale", List.of("images")),
          Map.entry("krea2/image.generate", List.of()),
          Map.entry("lama/image.inpaint", List.of("images", "masks")),
          Map.entry("ltx2/video.generate", List.of("images")),
          Map.entry("ltx2:base/video.generate", List.of("images")),
          Map.entry("minimax_h3/video.generate", List.of("images")),
          Map.entry("minimax_h3:base/video.generate", List.of("images")),
          Map.entry(
              "minimax_h3:ref2va/video.generate",
              List.of("audios", "guideAudios", "guideImages", "images", "videos")),
          Map.entry(
              "minimax_h3:ref2va_base/video.generate",
              List.of("audios", "guideAudios", "guideImages", "images", "videos")),
          Map.entry("minimax_h3_image/image.edit", List.of("images")),
          Map.entry("minimax_music3/audio.generate", List.of()),
          Map.entry("moge2/image.geometry", List.of("images")),
          Map.entry("moge3/image.geometry", List.of("images")),
          Map.entry("moss_image/image.generate", List.of()),
          Map.entry("moss_soundeffect/audio.generate", List.of()),
          Map.entry("moss_transcribe_diarize/audio.transcribe", List.of("audios")),
          Map.entry("nafnet/image.enhance", List.of("images")),
          Map.entry("nafnet:deblur/image.enhance", List.of("images")),
          Map.entry("qwen3_asr/audio.transcribe", List.of("audios")),
          Map.entry("qwen3_tts/audio.speech", List.of("references")),
          Map.entry("qwen3_tts:voicedesign/audio.speech", List.of()),
          Map.entry("qwen_image2_1/image.edit", List.of("images")),
          Map.entry("qwen_image2_1/image.generate", List.of()),
          Map.entry("real_cugan/image.upscale", List.of("images")),
          Map.entry("realesrgan/image.upscale", List.of("images")),
          Map.entry("realesrgan:animevideov3/image.upscale", List.of("images")),
          Map.entry("relay_vsr/video.upscale", List.of("videos")),
          Map.entry("rf_detr/image.detect", List.of("images")),
          Map.entry("rf_detr/video.track", List.of("videos")),
          Map.entry("rife/video.interpolate", List.of("videos")),
          Map.entry("sam/image.segment", List.of("images")),
          Map.entry("sam2_1/image.segment", List.of("images")),
          Map.entry("sam2_1/video.segment", List.of("videos")),
          Map.entry("sam3/image.segment", List.of("images")),
          Map.entry("sam3_1/image.segment", List.of("images")),
          Map.entry("sam3_1/video.segment", List.of("videos")),
          Map.entry("seedvr2/video.upscale", List.of("videos")),
          Map.entry("sidon/audio.enhance", List.of("audios")),
          Map.entry("siglip2/image.embed", List.of("images")),
          Map.entry("siglip2/text.embed", List.of()),
          Map.entry("stable_audio/audio.generate", List.of()),
          Map.entry("transnet2/video.shots", List.of("videos")),
          Map.entry("video_depth_anything/video.geometry", List.of("videos")),
          Map.entry("video_depth_anything:metric/video.geometry", List.of("videos")),
          Map.entry("vitmatte/image.matte", List.of("images", "masks")),
          Map.entry("voice_isolator/audio.enhance", List.of("audios")),
          Map.entry("voxcpm2/audio.speech", List.of("references")),
          Map.entry("yue2/audio.generate", List.of()),
          Map.entry("z_image/image.generate", List.of()),
          Map.entry("zonos2/audio.speech", List.of("references")),
          Map.entry("zonos3/audio.speech", List.of("references")));

  private Kinds() {}
}
