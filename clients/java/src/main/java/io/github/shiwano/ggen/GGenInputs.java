package io.github.shiwano.ggen;

import java.nio.file.Path;
import java.util.List;

/** Makes the file inputs of a request. */
public final class GGenInputs {
  private GGenInputs() {}

  /** The file at {@code path}. */
  public static GGenMedia media(String path) {
    return new GGenMedia(path, null);
  }

  /** The file at {@code path}. */
  public static GGenMedia media(Path path) {
    return media(path.toString());
  }

  /** The file at {@code path}, placed at {@code frame}. */
  public static GGenGuideMedia guide(String path, int frame) {
    return new GGenGuideMedia(path, null, frame);
  }

  /** The file at {@code path}, placed at {@code frame}. */
  public static GGenGuideMedia guide(Path path, int frame) {
    return guide(path.toString(), frame);
  }

  /** A take of {@code text} with the audio file at {@code path}. */
  public static GGenTake take(String text, String path) {
    return new GGenTake(text, media(path));
  }

  /** A take of {@code text} with the audio file at {@code path}. */
  public static GGenTake take(String text, Path path) {
    return take(text, path.toString());
  }

  /** The voice sample at {@code path}. */
  public static GGenVoiceReference voiceReference(String path) {
    return new GGenVoiceReference(media(path), null);
  }

  /** The voice sample at {@code path}. */
  public static GGenVoiceReference voiceReference(Path path) {
    return voiceReference(path.toString());
  }

  /** The voice sample at {@code path}, which says {@code text}. */
  public static GGenVoiceReference voiceReference(String path, String text) {
    return new GGenVoiceReference(media(path), text);
  }

  /** The voice sample at {@code path}, which says {@code text}. */
  public static GGenVoiceReference voiceReference(Path path, String text) {
    return voiceReference(path.toString(), text);
  }

  /** The WebM file at {@code path}. */
  public static GGenVideoInput video(String path) {
    return new GGenVideoInput(path, null, null, null, null);
  }

  /** The WebM file at {@code path}. */
  public static GGenVideoInput video(Path path) {
    return video(path.toString());
  }

  /** The frames at {@code fps} frames a second. */
  public static GGenVideoInput frames(List<GGenMedia> frames, double fps) {
    return new GGenVideoInput(null, null, List.copyOf(frames), fps, null);
  }

  /** The frames at {@code fps} frames a second, with {@code audio}. */
  public static GGenVideoInput frames(List<GGenMedia> frames, double fps, GGenMedia audio) {
    return new GGenVideoInput(null, null, List.copyOf(frames), fps, audio);
  }
}
