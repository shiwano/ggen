package io.github.shiwano.ggen;

import java.nio.file.Path;
import java.util.List;

/**
 * An input video: a WebM file, or frames at a frame rate with an optional audio file.
 *
 * @param path the path of a WebM file
 * @param upload the uploaded WebM file, {@code sha256:<hex>}
 * @param frames the frames
 * @param fps the frame rate of the frames
 * @param audio the audio of the frames, or null
 */
public record GGenVideoInput(
    String path, String upload, List<GGenMedia> frames, Double fps, GGenMedia audio) {
  /** The WebM file at {@code path}. */
  public static GGenVideoInput of(String path) {
    return new GGenVideoInput(path, null, null, null, null);
  }

  /** The WebM file at {@code path}. */
  public static GGenVideoInput of(Path path) {
    return of(path.toString());
  }

  /** The frames at {@code fps} frames a second. */
  public static GGenVideoInput fromFrames(List<GGenMedia> frames, double fps) {
    return new GGenVideoInput(null, null, List.copyOf(frames), fps, null);
  }

  /** The frames at {@code fps} frames a second, with {@code audio}. */
  public static GGenVideoInput fromFrames(List<GGenMedia> frames, double fps, GGenMedia audio) {
    return new GGenVideoInput(null, null, List.copyOf(frames), fps, audio);
  }
}
