// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import java.io.IOException;

/** {@code Detections} as JSON. */
public final class GGenDetections extends GGenFile {

  GGenDetections(JsonNode o, Moves moves) {
    super(o, moves);
  }

  /** Reads and parses the file. */
  public GGenDetectionsContent read() throws IOException {
    return read(GGenDetectionsContent.class);
  }
}
