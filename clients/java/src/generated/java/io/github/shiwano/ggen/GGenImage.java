// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;

/** An output of type {@code image}. */
public final class GGenImage extends GGenFile {
  private final int width;
  private final int height;

  GGenImage(JsonNode o, Moves moves) {
    super(o, moves);
    this.width = o.path("width").asInt();
    this.height = o.path("height").asInt();
  }

  /** The {@code width}. */
  public int width() {
    return width;
  }

  /** The {@code height}. */
  public int height() {
    return height;
  }
}
