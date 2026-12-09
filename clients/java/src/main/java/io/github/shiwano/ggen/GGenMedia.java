package io.github.shiwano.ggen;

import java.nio.file.Path;

/**
 * An input file: a path in a request. The request of a result has the upload the session ran with
 * in its place.
 *
 * @param path the path of the file, relative to the current directory
 * @param upload the uploaded content, {@code sha256:<hex>}
 */
public record GGenMedia(String path, String upload) {
  /** The file at {@code path}. */
  public static GGenMedia of(String path) {
    return new GGenMedia(path, null);
  }

  /** The file at {@code path}. */
  public static GGenMedia of(Path path) {
    return new GGenMedia(path.toString(), null);
  }
}
