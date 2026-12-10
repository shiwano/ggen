package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutionException;

/**
 * A {@code ggen serve} process. It lives until {@link #close} or its exit, and keeps the JVM alive
 * until then.
 */
public final class GGenServer implements AutoCloseable {
  private final Path binary;
  private final Process process;
  private final GGenBackend backend;
  private final Session.Tail stderr = new Session.Tail();
  private final Thread stderrReader;
  private final CompletableFuture<Void> exited = new CompletableFuture<>();
  private volatile boolean closing;
  private String host;
  private int port;

  private GGenServer(Path binary, Process process, GGenBackend backend) {
    this.binary = binary;
    this.process = process;
    this.backend = backend;
    this.stderrReader =
        Thread.ofPlatform()
            .daemon()
            .name("ggen-serve-stderr")
            .start(() -> stderr.drain(process.getErrorStream()));
  }

  static GGenServer start(
      Path binary, GGenBackend backend, List<String> args, Map<String, String> env)
      throws InterruptedException {
    List<String> command = new ArrayList<>();
    command.add(binary.toString());
    command.add("serve");
    command.addAll(args);
    command.add("--exit-on-stdin-eof");
    ProcessBuilder builder = new ProcessBuilder(command);
    builder.environment().remove("GGEN_API_KEY");
    builder.environment().putAll(env);
    Process process;
    try {
      process = builder.start();
    } catch (IOException e) {
      throw new GGenException(GGenErrorCode.PROCESS_EXITED, binary + ": " + Binaries.describe(e));
    }
    GGenServer server = new GGenServer(binary, process, backend);
    CompletableFuture<String> first = new CompletableFuture<>();
    Thread.ofPlatform()
        .name("ggen-serve-stdout")
        .start(() -> {
          try (BufferedReader reader =
              new BufferedReader(
                  new InputStreamReader(process.getInputStream(), StandardCharsets.UTF_8))) {
            first.complete(reader.readLine());
            while (reader.readLine() != null) {
              // discard
            }
          } catch (IOException e) {
            first.complete(null);
          } finally {
            server.waitForExit();
          }
        });
    String line;
    try {
      line = first.get();
    } catch (ExecutionException e) {
      line = null;
    } catch (InterruptedException e) {
      process.destroyForcibly();
      server.exitFailure();
      throw e;
    }
    if (line == null) {
      throw server.exitFailure();
    }
    JsonNode listening;
    try {
      listening = Json.MAPPER.readTree(line);
    } catch (IOException e) {
      listening = null;
    }
    if (listening == null
        || !"listening".equals(Json.text(listening, "event"))
        || !listening.path("host").isTextual()
        || !listening.path("port").isInt()) {
      process.destroyForcibly();
      server.exitFailure();
      throw new GGenException(
          GGenErrorCode.PROCESS_EXITED, binary + ": unexpected output: " + line.strip());
    }
    server.host = listening.get("host").asText();
    server.port = listening.get("port").asInt();
    return server;
  }

  private void waitForExit() {
    int status;
    while (true) {
      try {
        status = process.waitFor();
        stderrReader.join();
        break;
      } catch (InterruptedException e) {
        // keep waiting for the exit
      }
    }
    if (closing || status == 0) {
      exited.complete(null);
    } else {
      exited.completeExceptionally(failure(status));
    }
  }

  private GGenException failure(int status) {
    return new GGenException(
        GGenErrorCode.PROCESS_EXITED,
        binary + " exited (exit status " + status + ")",
        null,
        null,
        stderr.toString());
  }

  /** Waits for the exit and returns how the process exited. */
  private GGenException exitFailure() {
    boolean interrupted = false;
    while (true) {
      try {
        exited.get();
        break;
      } catch (InterruptedException e) {
        interrupted = true;
      } catch (ExecutionException e) {
        break;
      }
    }
    if (interrupted) {
      Thread.currentThread().interrupt();
    }
    return failure(process.exitValue());
  }

  /** The backend the server runs. */
  public GGenBackend backend() {
    return backend;
  }

  /** The address the server listens on. */
  public String host() {
    return host;
  }

  /** The port the server listens on. */
  public int port() {
    return port;
  }

  /**
   * The URL to pass to {@link GGenOptions#url}: the loopback address when the server listens on
   * every address.
   */
  public String url() {
    String h = host;
    if (h.equals("0.0.0.0")) {
      h = "127.0.0.1";
    } else if (h.equals("::")) {
      h = "[::1]";
    } else if (h.contains(":")) {
      h = "[" + h + "]";
    }
    return "http://" + h + ":" + port;
  }

  /** The process ID of {@code ggen serve}. */
  public long pid() {
    return process.pid();
  }

  /**
   * Completes when the process exits: normally after {@link #close} or an exit status of 0, else
   * exceptionally with a {@link GGenException} of {@link GGenErrorCode#PROCESS_EXITED}.
   */
  public CompletableFuture<Void> exited() {
    return exited.copy();
  }

  /** Cancels unfinished jobs and waits for the process to exit. */
  @Override
  public void close() {
    closing = true;
    try {
      process.getOutputStream().close();
    } catch (IOException e) {
      // the process exited
    }
    boolean interrupted = false;
    while (true) {
      try {
        exited.get();
        break;
      } catch (InterruptedException e) {
        interrupted = true;
      } catch (ExecutionException e) {
        break;
      }
    }
    if (interrupted) {
      Thread.currentThread().interrupt();
    }
  }
}
