package io.github.shiwano.ggen;

/** The output formats of an image operation. */
public final class GGenImageFormats {
  private GGenImageFormat image;

  private GGenImageFormats() {}

  /** The image as {@code format}. */
  public static GGenImageFormats image(GGenImageFormat format) {
    GGenImageFormats formats = new GGenImageFormats();
    formats.image = format;
    return formats;
  }

  /** The format of the image, or null for PNG. */
  public GGenImageFormat image() {
    return image;
  }
}
