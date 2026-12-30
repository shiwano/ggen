// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import java.io.IOException;

/** {@code Trajectories} as JSON. */
public final class GGenTrajectories extends GGenFile {

  GGenTrajectories(JsonNode o, Moves moves) {
    super(o, moves);
  }

  /** Reads and parses the file. */
  public GGenTrajectoriesContent read() throws IOException {
    return read(GGenTrajectoriesContent.class);
  }
}
