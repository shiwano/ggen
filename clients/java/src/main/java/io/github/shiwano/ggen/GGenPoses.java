package io.github.shiwano.ggen;

import java.io.IOException;
import java.nio.file.Path;

/** Poses as a JSON file. */
public final class GGenPoses extends GGenFile {
  GGenPoses(String name, String mediaType, long size, String sha256, Path origin, Moves moves) {
    super(name, mediaType, size, sha256, origin, moves);
  }

  /** Reads and parses the file. */
  public GGenPosesContent read() throws IOException {
    return Json.MAPPER.readValue(path().toFile(), GGenPosesContent.class);
  }
}
