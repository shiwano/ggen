// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import java.io.IOException;

/** {@code Beats} as JSON. */
public final class GGenBeats extends GGenFile {

  GGenBeats(JsonNode o, Moves moves) {
    super(o, moves);
  }

  /** Reads and parses the file. */
  public GGenBeatsContent read() throws IOException {
    return read(GGenBeatsContent.class);
  }
}
