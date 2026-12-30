// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import java.io.IOException;

/** {@code Embedding} as JSON. */
public final class GGenEmbedding extends GGenFile {

  GGenEmbedding(JsonNode o, Moves moves) {
    super(o, moves);
  }

  /** Reads and parses the file. */
  public GGenEmbeddingContent read() throws IOException {
    return read(GGenEmbeddingContent.class);
  }
}
