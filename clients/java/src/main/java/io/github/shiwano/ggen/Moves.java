package io.github.shiwano.ggen;

import java.nio.file.Path;
import java.util.HashMap;
import java.util.Map;

/**
 * Where {@link GGenFile#save} moved each session file, and the file's identity there, so a
 * resubmitted job's outputs point to it.
 */
final class Moves {
  record Moved(Path path, Object identity) {}

  private final Map<Path, Moved> moved = new HashMap<>();

  synchronized Moved get(Path origin) {
    return moved.get(origin);
  }

  synchronized void set(Path origin, Moved value) {
    moved.put(origin, value);
  }
}
