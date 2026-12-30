// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;

/** An output of type {@code audio}. */
public final class GGenAudio extends GGenFile {
  private final int sampleRate;
  private final int channels;

  GGenAudio(JsonNode o, Moves moves) {
    super(o, moves);
    this.sampleRate = o.path("sampleRate").asInt();
    this.channels = o.path("channels").asInt();
  }

  /** The {@code sampleRate}. */
  public int sampleRate() {
    return sampleRate;
  }

  /** The {@code channels}. */
  public int channels() {
    return channels;
  }
}
