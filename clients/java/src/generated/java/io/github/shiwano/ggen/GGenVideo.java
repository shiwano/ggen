// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;

/** An output of type {@code video}. */
public final class GGenVideo extends GGenFile {
  private final int count;
  private final int width;
  private final int height;
  private final double fps;
  private final GGenAudioTrack audio;

  GGenVideo(JsonNode o, Moves moves) {
    super(o, moves);
    this.count = o.path("count").asInt();
    this.width = o.path("width").asInt();
    this.height = o.path("height").asInt();
    this.fps = o.path("fps").asDouble();
    this.audio = Json.convert(o.get("audio"), GGenAudioTrack.class);
  }

  /** Number of frames. */
  public int count() {
    return count;
  }

  /** The {@code width}. */
  public int width() {
    return width;
  }

  /** The {@code height}. */
  public int height() {
    return height;
  }

  /** The {@code fps}. */
  public double fps() {
    return fps;
  }

  /** The {@code audio}. Null when absent. */
  public GGenAudioTrack audio() {
    return audio;
  }
}
