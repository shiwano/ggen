package io.github.shiwano.ggen;

import java.nio.file.Path;

/** A PNG image. */
public final class GGenImage extends GGenFile {
  private final int width;
  private final int height;

  GGenImage(
      String name,
      String mediaType,
      long size,
      String sha256,
      Path origin,
      Moves moves,
      int width,
      int height) {
    super(name, mediaType, size, sha256, origin, moves);
    this.width = width;
    this.height = height;
  }

  /** The width in pixels. */
  public int width() {
    return width;
  }

  /** The height in pixels. */
  public int height() {
    return height;
  }
}
