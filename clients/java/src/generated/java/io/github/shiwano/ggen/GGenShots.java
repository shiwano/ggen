// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import java.io.IOException;

/** {@code Shots} as JSON. */
public final class GGenShots extends GGenFile {

  GGenShots(JsonNode o, Moves moves) {
    super(o, moves);
  }

  /** Reads and parses the file. */
  public GGenShotsContent read() throws IOException {
    return read(GGenShotsContent.class);
  }
}
