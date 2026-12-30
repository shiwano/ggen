package io.github.shiwano.ggen;

import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutionException;

/** A process of a binary, whose stderr is read to its end. */
final class Child {
  final Process process;
  private final String name;
  private final Tail stderr = new Tail();
  private final Thread stderrReader;

  private Child(String name, Process process) {
    this.name = name;
    this.process = process;
    this.stderrReader =
        Thread.ofPlatform()
            .daemon()
            .name("ggen-stderr")
            .start(() -> stderr.drain(process.getErrorStream()));
  }

  /** Starts {@code binary} with {@code env}, as {@link #launch}. */
  static Child start(Path binary, List<String> args, Map<String, String> env) {
    List<String> command = new ArrayList<>();
    command.add(binary.toString());
    command.addAll(args);
    return launch(binary.toString(), command, env);
  }

  /**
   * Starts {@code command}, named {@code name} in failures, without the caller's {@code
   * GGEN_API_KEY} and with {@code env} added, or in the caller's environment when it is null.
   */
  static Child launch(String name, List<String> command, Map<String, String> env) {
    ProcessBuilder builder = new ProcessBuilder(command);
    if (env != null) {
      builder.environment().remove("GGEN_API_KEY");
      builder.environment().putAll(env);
    }
    try {
      return new Child(name, builder.start());
    } catch (IOException e) {
      throw new GGenException(GGenErrorCode.PROCESS_EXITED, name + ": " + Binaries.describe(e));
    }
  }

  /** The end of its stderr so far. */
  String stderr() {
    return stderr.toString();
  }

  /** Waits for the end of its stderr. */
  void endStderr() throws InterruptedException {
    stderrReader.join();
  }

  /** Waits for the exit and the end of its stderr whatever interrupts, and returns the status. */
  int waitFor() {
    while (true) {
      try {
        int status = process.waitFor();
        endStderr();
        return status;
      } catch (InterruptedException e) {
        // keep waiting for the exit
      }
    }
  }

  /** How the process, which exited, did. */
  GGenException failure() {
    return new GGenException(
        GGenErrorCode.PROCESS_EXITED,
        name + " exited (exit status " + process.exitValue() + ")",
        null,
        null,
        stderr());
  }

  /** Waits for {@code end} whatever interrupts, and leaves the thread interrupted if it was. */
  static void await(CompletableFuture<Void> end) {
    boolean interrupted = false;
    while (true) {
      try {
        end.get();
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

  /** The end of what a process writes to stderr. */
  private static final class Tail {
    private static final int SIZE = 16 * 1024;
    private byte[] buffer = new byte[0];

    void drain(InputStream in) {
      byte[] chunk = new byte[8192];
      try (in) {
        int n;
        while ((n = in.read(chunk)) != -1) {
          append(chunk, n);
        }
      } catch (IOException e) {
        // the process exited
      }
    }

    private synchronized void append(byte[] chunk, int n) {
      int keep = Math.min(buffer.length, SIZE - Math.min(n, SIZE));
      byte[] next = new byte[keep + Math.min(n, SIZE)];
      System.arraycopy(buffer, buffer.length - keep, next, 0, keep);
      System.arraycopy(chunk, n - Math.min(n, SIZE), next, keep, Math.min(n, SIZE));
      buffer = next;
    }

    @Override
    public synchronized String toString() {
      return new String(buffer, StandardCharsets.UTF_8);
    }
  }
}
