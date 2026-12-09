package io.github.shiwano.ggen;

/** The output formats of an audio operation. */
public final class GGenAudioFormats {
  private GGenAudioFormat audio;

  private GGenAudioFormats() {}

  /** The audio as {@code format}. */
  public static GGenAudioFormats audio(GGenAudioFormat format) {
    GGenAudioFormats formats = new GGenAudioFormats();
    formats.audio = format;
    return formats;
  }

  /** The format of the audio, or null for WAV. */
  public GGenAudioFormat audio() {
    return audio;
  }
}
