// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import java.io.IOException;

/** A {@code Transcript} as JSON. */
public final class GGenTranscript extends GGenFile {

  GGenTranscript(JsonNode o, Moves moves) {
    super(o, moves);
  }

  /** Reads and parses the file. */
  public GGenTranscriptContent read() throws IOException {
    return read(GGenTranscriptContent.class);
  }
}
