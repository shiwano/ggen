package io.github.shiwano.ggen;

/** An output of a job: a {@link GGenFile} or {@link GGenImages}. */
public abstract sealed class GGenOutput permits OutputFile, GGenImages {
  private final String name;
  private final String mediaType;

  GGenOutput(String name, String mediaType) {
    this.name = name;
    this.mediaType = mediaType;
  }

  /** The name of the output, such as {@code image}. */
  public String name() {
    return name;
  }

  /** The media type, such as {@code image/png}. */
  public String mediaType() {
    return mediaType;
  }
}
