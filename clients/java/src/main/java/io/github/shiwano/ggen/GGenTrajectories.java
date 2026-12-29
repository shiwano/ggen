package io.github.shiwano.ggen;

import java.io.IOException;
import java.nio.file.Path;

/** Trajectories as a JSON file. */
public final class GGenTrajectories extends GGenFile {
  GGenTrajectories(
      String name, String mediaType, long size, String sha256, Path origin, Moves moves) {
    super(name, mediaType, size, sha256, origin, moves);
  }

  /** Reads and parses the file. */
  public GGenTrajectoriesContent read() throws IOException {
    return Json.MAPPER.readValue(path().toFile(), GGenTrajectoriesContent.class);
  }
}
