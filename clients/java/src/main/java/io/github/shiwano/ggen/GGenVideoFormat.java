package io.github.shiwano.ggen;

import com.fasterxml.jackson.annotation.JsonProperty;

/** A video file format. */
public enum GGenVideoFormat {
  /** WebM with VP9 video and Vorbis audio. */
  @JsonProperty("webm")
  WEBM
}
