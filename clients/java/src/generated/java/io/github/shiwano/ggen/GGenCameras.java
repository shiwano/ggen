// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import java.io.IOException;

/** {@code Cameras} as JSON. */
public final class GGenCameras extends GGenFile {

  GGenCameras(JsonNode o, Moves moves) {
    super(o, moves);
  }

  /** Reads and parses the file. */
  public GGenCamerasContent read() throws IOException {
    return read(GGenCamerasContent.class);
  }
}
