package io.github.shiwano.ggen;

import java.nio.file.Path;

/**
 * An input file placed at a frame.
 *
 * @param path the path of the file, relative to the current directory
 * @param upload the uploaded content, {@code sha256:<hex>}
 * @param frame the 0-based frame
 */
public record GGenGuideMedia(String path, String upload, int frame) {
  /** The file at {@code path}, placed at {@code frame}. */
  public static GGenGuideMedia of(String path, int frame) {
    return new GGenGuideMedia(path, null, frame);
  }

  /** The file at {@code path}, placed at {@code frame}. */
  public static GGenGuideMedia of(Path path, int frame) {
    return new GGenGuideMedia(path.toString(), null, frame);
  }
}
