package io.github.shiwano.ggen;

import java.io.IOException;
import java.nio.file.Path;

/** Tracks as a JSON file. */
public final class GGenTracks extends GGenFile {
  GGenTracks(String name, String mediaType, long size, String sha256, Path origin, Moves moves) {
    super(name, mediaType, size, sha256, origin, moves);
  }

  /** Reads and parses the file. */
  public GGenTracksContent read() throws IOException {
    return Json.MAPPER.readValue(path().toFile(), GGenTracksContent.class);
  }
}
