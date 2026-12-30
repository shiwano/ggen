// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import java.io.IOException;

/** {@code Classes} as JSON. */
public final class GGenClasses extends GGenFile {

  GGenClasses(JsonNode o, Moves moves) {
    super(o, moves);
  }

  /** Reads and parses the file. */
  public GGenClassesContent read() throws IOException {
    return read(GGenClassesContent.class);
  }
}
