// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import java.io.IOException;

/** {@code Caption} as JSON. */
public final class GGenCaption extends GGenFile {

  GGenCaption(JsonNode o, Moves moves) {
    super(o, moves);
  }

  /** Reads and parses the file. */
  public GGenCaptionContent read() throws IOException {
    return read(GGenCaptionContent.class);
  }
}
