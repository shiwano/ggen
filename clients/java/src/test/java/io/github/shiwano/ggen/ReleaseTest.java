package io.github.shiwano.ggen;

import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import org.junit.jupiter.api.Assumptions;
import org.junit.jupiter.api.Test;

class ReleaseTest {
  /**
   * Downloads the CPU binary of the server version into {@code $GGEN_RESOLVE_DIR} and appends
   * {@code GGEN_BIN=<its path>} to {@code $GGEN_RESOLVE_ENV}, for testing a release against it.
   */
  @Test
  void resolveTheReleasedBinary() throws Exception {
    String dir = System.getenv("GGEN_RESOLVE_DIR");
    Assumptions.assumeTrue(dir != null && !dir.isEmpty(), "GGEN_RESOLVE_DIR is not set");
    Resolver.Resolved resolved =
        Resolver.resolve(new BinaryOptions(Path.of(dir), true, true, null, null), GGenBackend.CPU);
    Files.writeString(
        Path.of(System.getenv("GGEN_RESOLVE_ENV")),
        "GGEN_BIN=" + resolved.path() + "\n",
        StandardOpenOption.CREATE,
        StandardOpenOption.APPEND);
  }
}
