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
  private final Child child;
  private final GGenBackend backend;
  private final CompletableFuture<Void> exited = new CompletableFuture<>();
  private volatile boolean closing;
  private String host;
  private int port;

  private GGenServer(Child child, GGenBackend backend) {
    this.child = child;
    this.backend = backend;
  }

  static GGenServer start(
      Path binary, GGenBackend backend, List<String> args, Map<String, String> env)
      throws InterruptedException {
    List<String> command = new ArrayList<>();
    command.add("serve");
    command.addAll(args);
    command.add("--exit-on-stdin-eof");
    Child child = Child.start(binary, command, env);
    GGenServer server = new GGenServer(child, backend);
    CompletableFuture<String> first = new CompletableFuture<>();
    Thread.ofPlatform()
        .name("ggen-serve-stdout")
        .start(() -> {
          try (BufferedReader reader =
              new BufferedReader(
                  new InputStreamReader(child.process.getInputStream(), StandardCharsets.UTF_8))) {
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
      child.process.destroyForcibly();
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
      child.process.destroyForcibly();
      server.exitFailure();
      throw new GGenException(
          GGenErrorCode.PROCESS_EXITED, binary + ": unexpected output: " + line.strip());
    }
    server.host = listening.get("host").asText();
    server.port = listening.get("port").asInt();
    return server;
  }

  private void waitForExit() {
    int status = child.waitFor();
    if (closing || status == 0) {
      exited.complete(null);
    } else {
      exited.completeExceptionally(child.failure());
    }
  }

  /** Waits for the exit and returns how the process exited. */
  private GGenException exitFailure() {
    Child.await(exited);
    return child.failure();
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
    return child.process.pid();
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
      child.process.getOutputStream().close();
    } catch (IOException e) {
      // the process exited
    }
    Child.await(exited);
  }
}
