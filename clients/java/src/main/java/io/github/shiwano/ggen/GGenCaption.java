package io.github.shiwano.ggen;

import java.io.IOException;
import java.nio.file.Path;

/** Caption as a JSON file. */
public final class GGenCaption extends GGenFile {
  GGenCaption(String name, String mediaType, long size, String sha256, Path origin, Moves moves) {
    super(name, mediaType, size, sha256, origin, moves);
  }

  /** Reads and parses the file. */
  public GGenCaptionContent read() throws IOException {
    return Json.MAPPER.readValue(path().toFile(), GGenCaptionContent.class);
  }
}
