package io.github.shiwano.ggen;

import java.nio.file.Path;

/** A WebM file. */
public final class GGenVideo extends GGenFile {
  private final int width;
  private final int height;
  private final double fps;
  private final int count;
  private final GGenAudioTrack audio;

  GGenVideo(
      String name,
      String mediaType,
      long size,
      String sha256,
      Path origin,
      Moves moves,
      int width,
      int height,
      double fps,
      int count,
      GGenAudioTrack audio) {
    super(name, mediaType, size, sha256, origin, moves);
    this.width = width;
    this.height = height;
    this.fps = fps;
    this.count = count;
    this.audio = audio;
  }

  /** The width in pixels. */
  public int width() {
    return width;
  }

  /** The height in pixels. */
  public int height() {
    return height;
  }

  /** The frame rate. */
  public double fps() {
    return fps;
  }

  /** The number of frames. */
  public int count() {
    return count;
  }

  /** The audio track, or null. */
  public GGenAudioTrack audio() {
    return audio;
  }
}
