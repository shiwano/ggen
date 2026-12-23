package io.github.shiwano.ggen;

import java.nio.file.Path;

/**
 * Float32 values without a header, {@code channels} per pixel, row by row from the top left; for
 * video, frame after frame.
 */
public final class GGenRaster extends GGenFile {
  private final int width;
  private final int height;
  private final int channels;
  private final String dtype;
  private final String byteOrder;
  private final String layout;
  private final Integer count;
  private final Double fps;

  GGenRaster(
      String name,
      String mediaType,
      long size,
      String sha256,
      Path origin,
      Moves moves,
      int width,
      int height,
      int channels,
      String dtype,
      String byteOrder,
      String layout,
      Integer count,
      Double fps) {
    super(name, mediaType, size, sha256, origin, moves);
    this.width = width;
    this.height = height;
    this.channels = channels;
    this.dtype = dtype;
    this.byteOrder = byteOrder;
    this.layout = layout;
    this.count = count;
    this.fps = fps;
  }

  /** The width in pixels. */
  public int width() {
    return width;
  }

  /** The height in pixels. */
  public int height() {
    return height;
  }

  /** The number of values per pixel. */
  public int channels() {
    return channels;
  }

  /** The type of a value, {@code float32}. */
  public String dtype() {
    return dtype;
  }

  /** The byte order of a value, {@code little}. */
  public String byteOrder() {
    return byteOrder;
  }

  /** The order of the values, {@code hwc}. */
  public String layout() {
    return layout;
  }

  /** The number of frames of a video, or null. */
  public Integer count() {
    return count;
  }

  /** The frame rate of a video, or null. */
  public Double fps() {
    return fps;
  }
}
