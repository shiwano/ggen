// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import java.io.IOException;

/** {@code Tracks} as JSON. */
public final class GGenTracks extends GGenFile {

  GGenTracks(JsonNode o, Moves moves) {
    super(o, moves);
  }

  /** Reads and parses the file. */
  public GGenTracksContent read() throws IOException {
    return read(GGenTracksContent.class);
  }
}
