package io.github.shiwano.ggen;

import java.util.Arrays;
import java.util.List;

/**
 * The output formats of a video operation: the video with its audio inside, the default, and any of
 * its frames beside it, its frames, one frame, its audio alone, or the values of its frames.
 */
public final class GGenVideoFormats {
  private GGenVideoFormat video;
  private List<Integer> frames;
  private GGenImageFormat images;
  private GGenImageFormat image;
  private Integer frame;
  private GGenAudioFormat audio;
  private GGenRasterFormat raster;

  private GGenVideoFormats() {}

  /** The video as {@code format}, with its audio inside. */
  public static GGenVideoFormats video(GGenVideoFormat format) {
    GGenVideoFormats formats = new GGenVideoFormats();
    formats.video = format;
    return formats;
  }

  /**
   * The video as {@code format}, with its audio inside, and its 0-based {@code frames} as PNG, in
   * the output {@code frames}. A negative one counts from the end: -1 is the last.
   */
  public static GGenVideoFormats video(GGenVideoFormat format, int... frames) {
    GGenVideoFormats formats = video(format);
    formats.frames = Arrays.stream(frames).boxed().toList();
    return formats;
  }

  /** The frames, each as {@code format}, in the output {@code frames}. */
  public static GGenVideoFormats images(GGenImageFormat format) {
    GGenVideoFormats formats = new GGenVideoFormats();
    formats.images = format;
    return formats;
  }

  /**
   * The 0-based {@code frame} alone as {@code format}, in the output {@code image}. A negative one
   * counts from the end: -1 is the last.
   */
  public static GGenVideoFormats image(GGenImageFormat format, int frame) {
    GGenVideoFormats formats = new GGenVideoFormats();
    formats.image = format;
    formats.frame = frame;
    return formats;
  }

  /** The audio alone as {@code format}, in the output {@code audio}. */
  public static GGenVideoFormats audio(GGenAudioFormat format) {
    GGenVideoFormats formats = new GGenVideoFormats();
    formats.audio = format;
    return formats;
  }

  /** The values of every frame as {@code format}. */
  public static GGenVideoFormats raster(GGenRasterFormat format) {
    GGenVideoFormats formats = new GGenVideoFormats();
    formats.raster = format;
    return formats;
  }

  /** The format of the video, or null. */
  public GGenVideoFormat video() {
    return video;
  }

  /** The 0-based frames given beside the video, or null. */
  public List<Integer> frames() {
    return frames;
  }

  /** The format of the frames, or null. */
  public GGenImageFormat images() {
    return images;
  }

  /** The format of the one frame, or null. */
  public GGenImageFormat image() {
    return image;
  }

  /** The 0-based frame given alone, or null. */
  public Integer frame() {
    return frame;
  }

  /** The format of the audio given alone, or null. */
  public GGenAudioFormat audio() {
    return audio;
  }

  /** The format of the values of the frames, or null. */
  public GGenRasterFormat raster() {
    return raster;
  }
}
