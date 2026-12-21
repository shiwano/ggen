package io.github.shiwano.ggen;

import java.io.IOException;
import java.nio.file.Path;

/** Camera intrinsics as a JSON file. */
public final class GGenIntrinsics extends GGenFile {
  GGenIntrinsics(
      String name, String mediaType, long size, String sha256, Path origin, Moves moves) {
    super(name, mediaType, size, sha256, origin, moves);
  }

  /** Reads and parses the file. */
  public GGenIntrinsicsContent read() throws IOException {
    return Json.MAPPER.readValue(path().toFile(), GGenIntrinsicsContent.class);
  }
}
