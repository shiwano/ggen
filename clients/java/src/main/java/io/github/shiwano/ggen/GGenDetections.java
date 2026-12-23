package io.github.shiwano.ggen;

import java.io.IOException;
import java.nio.file.Path;

/** Detections as a JSON file. */
public final class GGenDetections extends GGenFile {
  GGenDetections(
      String name, String mediaType, long size, String sha256, Path origin, Moves moves) {
    super(name, mediaType, size, sha256, origin, moves);
  }

  /** Reads and parses the file. */
  public GGenDetectionsContent read() throws IOException {
    return Json.MAPPER.readValue(path().toFile(), GGenDetectionsContent.class);
  }
}
