package io.github.shiwano.ggen;

import com.fasterxml.jackson.annotation.JsonProperty;

/** An audio file format. */
public enum GGenAudioFormat {
  /** WAV, the default. */
  @JsonProperty("wav")
  WAV,
  /** Ogg Vorbis. */
  @JsonProperty("ogg")
  OGG
}
