// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import java.io.IOException;

/** {@code Intrinsics} as JSON. */
public final class GGenIntrinsics extends GGenFile {

  GGenIntrinsics(JsonNode o, Moves moves) {
    super(o, moves);
  }

  /** Reads and parses the file. */
  public GGenIntrinsicsContent read() throws IOException {
    return read(GGenIntrinsicsContent.class);
  }
}
