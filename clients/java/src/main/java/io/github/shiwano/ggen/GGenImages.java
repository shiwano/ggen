package io.github.shiwano.ggen;

import java.util.List;

/** A sequence of images, such as the frames of a video. */
public final class GGenImages extends GGenOutput {
  private final int count;
  private final int width;
  private final int height;
  private final double fps;
  private final List<GGenImage> items;

  GGenImages(
      String name,
      String mediaType,
      int count,
      int width,
      int height,
      double fps,
      List<GGenImage> items) {
    super(name, mediaType);
    this.count = count;
    this.width = width;
    this.height = height;
    this.fps = fps;
    this.items = List.copyOf(items);
  }

  /** The number of images. */
  public int count() {
    return count;
  }

  /** The width of each image in pixels. */
  public int width() {
    return width;
  }

  /** The height of each image in pixels. */
  public int height() {
    return height;
  }

  /** The frame rate of the frames of a video, else 0. */
  public double fps() {
    return fps;
  }

  /** The images. */
  public List<GGenImage> items() {
    return items;
  }
}
