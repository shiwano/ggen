package io.github.shiwano.ggen;

import java.nio.file.Path;

/** A WAV or Ogg Vorbis file. */
public final class GGenAudio extends GGenFile {
  private final int sampleRate;
  private final int channels;

  GGenAudio(
      String name,
      String mediaType,
      long size,
      String sha256,
      Path origin,
      Moves moves,
      int sampleRate,
      int channels) {
    super(name, mediaType, size, sha256, origin, moves);
    this.sampleRate = sampleRate;
    this.channels = channels;
  }

  /** The sample rate in Hz. */
  public int sampleRate() {
    return sampleRate;
  }

  /** The number of channels. */
  public int channels() {
    return channels;
  }
}
