package io.github.shiwano.ggen;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.fail;

import com.fasterxml.jackson.databind.JsonNode;
import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.Future;

final class Support {
  static final Path ROOT = Path.of("../..").toAbsolutePath().normalize();
  static final Path MEDIA = ROOT.resolve("tests/conformance/media");
  static final Path BINARY = binaryUnderTest();

  private Support() {}

  private static Path binaryUnderTest() {
    String bin = System.getenv("GGEN_BIN");
    if (bin != null && !bin.isEmpty()) {
      return Path.of(bin);
    }
    return ROOT.resolve("target/debug").resolve(Binaries.isWindows() ? "ggen.exe" : "ggen");
  }

  /** A binaryDir whose cpu backend, and metal on Apple silicon, link to the binary under test. */
  static Path testBinaryDir(Path dir) throws IOException {
    String platform = Binaries.platform();
    for (GGenBackend backend : List.of(GGenBackend.CPU, GGenBackend.METAL)) {
      if (backend == GGenBackend.METAL && !platform.equals("darwin-arm64")) {
        continue;
      }
      Path exe = Binaries.executable(dir.resolve(GGenVersion.SERVER), platform, backend);
      Files.createDirectories(exe.getParent());
      Files.createSymbolicLink(exe, BINARY);
    }
    return dir;
  }

  /** The options of a session of the fake engine on the binary under test. */
  static GGenOptions fakeOptions(Path temp) throws IOException {
    return new GGenOptions()
        .binaryDir(testBinaryDir(temp.resolve("bin")))
        .modelDir(Files.createDirectories(temp.resolve("models")))
        .backend(GGenBackend.CPU)
        .engine("fake");
  }

  static GGen openFake(Path temp) throws IOException, InterruptedException {
    return GGen.open(fakeOptions(temp));
  }

  /** A {@code ggen serve} of the binary under test; it ends at close. */
  static final class Served implements AutoCloseable {
    final Process process;
    final int port;

    Served(List<String> args, Map<String, String> env) throws IOException {
      List<String> command =
          new ArrayList<>(List.of(BINARY.toString(), "serve", "--exit-on-stdin-eof"));
      command.addAll(args);
      ProcessBuilder builder =
          new ProcessBuilder(command).redirectError(ProcessBuilder.Redirect.DISCARD);
      builder.environment().putAll(env);
      process = builder.start();
      BufferedReader reader =
          new BufferedReader(
              new InputStreamReader(process.getInputStream(), StandardCharsets.UTF_8));
      JsonNode ready = Json.MAPPER.readTree(reader.readLine());
      port = ready.get("port").asInt();
    }

    String url() {
      return "http://127.0.0.1:" + port;
    }

    @Override
    public void close() throws IOException {
      process.getOutputStream().close();
      process.onExit().join();
    }
  }

  static GGenException expectCode(GGenErrorCode code, Throwable error) {
    GGenException e = assertInstanceOf(GGenException.class, error, String.valueOf(error));
    assertEquals(code, e.code(), e.getMessage());
    return e;
  }

  interface Call {
    void call() throws Exception;
  }

  static GGenException expectCode(GGenErrorCode code, Call call) {
    try {
      call.call();
    } catch (GGenException e) {
      return expectCode(code, (Throwable) e);
    } catch (Exception e) {
      fail("want " + code + ", got " + e, e);
    }
    return fail("want " + code + ", got no failure");
  }

  static Throwable failure(Future<?> future) throws InterruptedException {
    try {
      future.get();
    } catch (ExecutionException e) {
      return e.getCause();
    } catch (java.util.concurrent.CancellationException e) {
      return e;
    }
    return fail("the future succeeded");
  }
}
