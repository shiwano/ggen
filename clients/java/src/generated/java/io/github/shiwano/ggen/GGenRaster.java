// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;

/**
 * Float32 values without a header, {@code channels} per pixel, row by row from the top left; for
 * video, frame after frame.
 */
public final class GGenRaster extends GGenFile {
  private final int width;
  private final int height;
  private final int channels;
  private final String dtype;
  private final String byteOrder;
  private final String layout;
  private final Integer count;
  private final Double fps;

  GGenRaster(JsonNode o, Moves moves) {
    super(o, moves);
    this.width = o.path("width").asInt();
    this.height = o.path("height").asInt();
    this.channels = o.path("channels").asInt();
    this.dtype = Json.text(o, "dtype");
    this.byteOrder = Json.text(o, "byteOrder");
    this.layout = Json.text(o, "layout");
    this.count = Json.convert(o.get("count"), Integer.class);
    this.fps = Json.convert(o.get("fps"), Double.class);
  }

  /** The {@code width}. */
  public int width() {
    return width;
  }

  /** The {@code height}. */
  public int height() {
    return height;
  }

  /** The {@code channels}. */
  public int channels() {
    return channels;
  }

  /** The {@code dtype}. */
  public String dtype() {
    return dtype;
  }

  /** The {@code byteOrder}. */
  public String byteOrder() {
    return byteOrder;
  }

  /** The {@code layout}. */
  public String layout() {
    return layout;
  }

  /** The number of frames. Present for video. Null when absent. */
  public Integer count() {
    return count;
  }

  /** Present for video. Null when absent. */
  public Double fps() {
    return fps;
  }
}
