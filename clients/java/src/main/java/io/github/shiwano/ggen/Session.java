package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.concurrent.BlockingQueue;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.function.Consumer;

/** One {@code ggen session} process and the JSON lines exchanged with it. */
final class Session {
  /** The default {@code --max-job-bytes} of {@code ggen session}. */
  static final int MAX_LINE_BYTES = 16 << 20;

  private static final byte[] END = new byte[0];

  private final Path binary;
  private final Process process;
  private final Tail stderr = new Tail();
  private final BlockingQueue<byte[]> outbox = new LinkedBlockingQueue<>();
  private final CompletableFuture<Void> ready = new CompletableFuture<>();
  private final CompletableFuture<Void> done = new CompletableFuture<>();
  private final Thread stderrReader;
  private final Consumer<GGenProvision> onProvision;
  private volatile GGenBackend backend;

  private final Object lock = new Object();
  private final Map<String, Job> pending = new HashMap<>();
  private final Map<String, CompletableFuture<GGenHealth>> queries = new HashMap<>();
  private boolean closing;
  private boolean inputEnded;
  private GGenException exitError;

  /** An event of a job, or its end. */
  sealed interface Item permits Event, End {}

  record Event(JsonNode event) implements Item {}

  record End(JsonNode succeeded, GGenException error, boolean cancelled) implements Item {}

  /** A submitted job. Its events wait in a queue for the thread of the job. */
  static final class Job {
    final String id;
    final BlockingQueue<Item> items = new LinkedBlockingQueue<>();
    private boolean ended;

    Job(String id) {
      this.id = id;
    }

    void notify(JsonNode event) {
      items.add(new Event(event));
    }

    synchronized void finish(End end) {
      if (!ended) {
        ended = true;
        items.add(end);
      }
    }
  }

  private Session(Path binary, Process process, Consumer<GGenProvision> onProvision) {
    this.binary = binary;
    this.process = process;
    this.onProvision = onProvision;
    this.stderrReader =
        Thread.ofPlatform()
            .daemon()
            .name("ggen-session-stderr")
            .start(() -> stderr.drain(process.getErrorStream()));
  }

  static Session start(Path binary, List<String> args, Map<String, String> env)
      throws InterruptedException {
    return start(binary, args, env, null, false);
  }

  /**
   * Starts a session; what {@code onProvision} throws fails the start and ends the input. With
   * {@code provisioned}, an interrupt ends the input and waits for the exit, so the process stops
   * its instance.
   */
  static Session start(
      Path binary,
      List<String> args,
      Map<String, String> env,
      Consumer<GGenProvision> onProvision,
      boolean provisioned)
      throws InterruptedException {
    List<String> command = new ArrayList<>();
    command.add(binary.toString());
    command.add("session");
    command.addAll(args);
    ProcessBuilder builder = new ProcessBuilder(command);
    builder.environment().remove("GGEN_API_KEY");
    builder.environment().putAll(env);
    Process process;
    try {
      process = builder.start();
    } catch (IOException e) {
      throw new GGenException(GGenErrorCode.PROCESS_EXITED, binary + ": " + Binaries.describe(e));
    }
    Session s = new Session(binary, process, onProvision);
    Thread.ofPlatform().daemon().name("ggen-session-writer").start(s::write);
    Thread.ofPlatform().daemon().name("ggen-session-reader").start(s::read);
    try {
      s.ready.get();
      return s;
    } catch (ExecutionException e) {
      s.close();
      throw GGen.rethrow(e.getCause());
    } catch (InterruptedException e) {
      if (!provisioned) {
        process.destroyForcibly();
        s.close();
        throw e;
      }
      s.close();
      Thread.interrupted();
      throw e;
    }
  }

  GGenBackend backend() {
    return backend;
  }

  long pid() {
    return process.pid();
  }

  private void send(byte[] line) {
    synchronized (outbox) {
      if (!inputEnded) {
        outbox.add(line);
      }
    }
  }

  private void endInput() {
    synchronized (outbox) {
      if (!inputEnded) {
        inputEnded = true;
        outbox.add(END);
      }
    }
  }

  private void write() {
    try (OutputStream stdin = process.getOutputStream()) {
      while (true) {
        byte[] line = outbox.take();
        if (line == END) {
          return;
        }
        stdin.write(line);
        stdin.flush();
      }
    } catch (IOException | InterruptedException e) {
      // the process exited
    }
  }

  private void read() {
    boolean isReady = false;
    try (BufferedReader reader =
        new BufferedReader(
            new InputStreamReader(process.getInputStream(), StandardCharsets.UTF_8), 64 << 10)) {
      String line;
      while ((line = reader.readLine()) != null) {
        JsonNode e;
        try {
          e = Json.MAPPER.readTree(line);
        } catch (IOException ignored) {
          continue;
        }
        if (e == null || !e.isObject()) {
          continue;
        }
        String type = Json.text(e, "type");
        try {
          if (isReady) {
            receive(e, type);
          } else if ("provision".equals(type)) {
            provision(e);
          } else if ("ready".equals(type)) {
            backend = backendOf(e.get("health"));
            isReady = true;
            ready.complete(null);
          } else if ("error".equals(type)) {
            GGenException failure = errorOf(e.get("error"), null, stderr.toString());
            ready.completeExceptionally(failure);
          }
        } catch (GGenException failure) {
          if (isReady) {
            refuse(e, type, failure);
          } else {
            ready.completeExceptionally(failure);
          }
        }
      }
    } catch (IOException e) {
      // the process exited
    } finally {
      exited();
    }
  }

  private static GGenBackend backendOf(JsonNode health) {
    JsonNode name = health == null ? null : health.get("backend");
    if (name != null && !name.isTextual()) {
      throw new GGenException(GGenErrorCode.INTERNAL, "unexpected backend: " + name);
    }
    return GGenBackend.of(Json.text(health, "backend"));
  }

  /**
   * Fails what waits for {@code e}. A job's ID stays taken until its terminal event arrives, unless
   * {@code e} is a terminal one.
   */
  private void refuse(JsonNode e, String type, GGenException reason) {
    String id = Json.text(e, "id");
    if (id == null) {
      return;
    }
    GGenException failure =
        new GGenException(GGenErrorCode.INTERNAL, "an unreadable event: " + reason.getMessage());
    boolean terminal =
        "succeeded".equals(type)
            || "failed".equals(type)
            || "cancelled".equals(type)
            || "error".equals(type);
    CompletableFuture<GGenHealth> query;
    Job job;
    synchronized (lock) {
      query = queries.remove(id);
      job = query == null ? pending.get(id) : null;
      if (job != null && terminal) {
        pending.remove(id);
      }
    }
    if (query != null) {
      query.completeExceptionally(failure);
      return;
    }
    if (job == null) {
      return;
    }
    if (!terminal) {
      cancel(job);
    }
    job.finish(new End(null, failure, false));
  }

  private void provision(JsonNode e) {
    if (onProvision == null || ready.isDone()) {
      return;
    }
    try {
      onProvision.accept(
          new GGenProvision(
              Json.text(e, "name"), Json.text(e, "status"), e.path("elapsedMs").asLong()));
    } catch (Throwable t) {
      ready.completeExceptionally(t);
      endInput();
    }
  }

  private void exited() {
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
    GGenException failure =
        new GGenException(
            GGenErrorCode.PROCESS_EXITED,
            binary + " exited (exit status " + status + ")",
            null,
            null,
            stderr.toString());
    List<Job> jobs;
    List<CompletableFuture<GGenHealth>> waiting;
    boolean closed;
    synchronized (lock) {
      exitError = failure;
      jobs = new ArrayList<>(pending.values());
      waiting = new ArrayList<>(queries.values());
      pending.clear();
      queries.clear();
      closed = closing;
    }
    ready.completeExceptionally(failure);
    endInput();
    for (Job job : jobs) {
      job.finish(
          new End(
              null,
              closed
                  ? new GGenException(GGenErrorCode.CANCELLED, "the session was closed")
                  : failure,
              false));
    }
    for (CompletableFuture<GGenHealth> query : waiting) {
      query.completeExceptionally(failure);
    }
    done.complete(null);
  }

  private void receive(JsonNode e, String type) {
    String id = Json.text(e, "id");
    if (id == null || id.isEmpty()) {
      return;
    }
    if ("health".equals(type) || "error".equals(type)) {
      CompletableFuture<GGenHealth> query;
      synchronized (lock) {
        query = queries.get(id);
      }
      if (query != null) {
        GGenHealth health = null;
        if ("health".equals(type)) {
          health = Json.convert(e.get("health"), GGenHealth.class);
          if (health == null) {
            throw new GGenException(GGenErrorCode.INTERNAL, "a health event without health");
          }
        }
        synchronized (lock) {
          queries.remove(id);
        }
        if (health != null) {
          query.complete(health);
        } else {
          query.completeExceptionally(errorOf(e.get("error"), null, null));
        }
        return;
      }
    }
    Job job;
    synchronized (lock) {
      job = pending.get(id);
    }
    if (job == null || type == null) {
      return;
    }
    switch (type) {
      case "status" -> {
        if (Json.text(e, "status") == null) {
          throw new GGenException(GGenErrorCode.INTERNAL, "a status event without status");
        }
        job.notify(e);
      }
      case "log" -> job.notify(e);
      case "succeeded" -> {
        if (e.hasNonNull("outputs") && !e.get("outputs").isArray()) {
          throw new GGenException(GGenErrorCode.INTERNAL, "outputs is not an array");
        }
        settle(id);
        job.finish(new End(e, null, false));
      }
      case "failed" -> {
        List<GGenLogRecord> log = new ArrayList<>();
        JsonNode records = e.get("log");
        if (records != null && records.isArray()) {
          for (JsonNode record : records) {
            log.add(Json.convert(record, GGenLogRecord.class));
          }
        }
        settle(id);
        job.finish(new End(null, errorOf(e.get("error"), List.copyOf(log), null), false));
      }
      case "cancelled" -> {
        settle(id);
        job.finish(new End(null, null, true));
      }
      case "error" -> {
        settle(id);
        job.finish(new End(null, errorOf(e.get("error"), null, null), false));
      }
      default -> {}
    }
  }

  private void settle(String id) {
    synchronized (lock) {
      pending.remove(id);
    }
  }

  static GGenException errorOf(JsonNode error, List<GGenLogRecord> log, String stderr) {
    if (error == null || !error.isObject()) {
      return new GGenException(
          GGenErrorCode.INTERNAL, "an error event without an error", null, log, stderr);
    }
    GGenErrorCode code = GGenErrorCode.of(Json.text(error, "code"));
    String message = Json.text(error, "message");
    return new GGenException(
        code, message == null ? "" : message, Json.text(error, "field"), log, stderr);
  }

  private void checkOpen() {
    if (exitError != null) {
      throw exitError;
    }
    if (closing) {
      throw new GGenException(GGenErrorCode.PROCESS_EXITED, "the session is closed");
    }
  }

  Job submit(String id, ObjectNode request) {
    ObjectNode message = Json.MAPPER.createObjectNode().put("type", "submit").put("id", id);
    message.set("request", request);
    byte[] line = Json.bytes(message);
    if (line.length + 1 > MAX_LINE_BYTES) {
      throw new GGenException(
          GGenErrorCode.PAYLOAD_TOO_LARGE, "the request exceeds " + MAX_LINE_BYTES + " bytes");
    }
    Job job = new Job(id);
    synchronized (lock) {
      checkOpen();
      if (pending.containsKey(id)) {
        throw new GGenException(GGenErrorCode.JOB_CONFLICT, "job " + id + " is already running");
      }
      pending.put(id, job);
    }
    send(withNewline(line));
    return job;
  }

  /**
   * Asks the process to cancel {@code job} unless it ended; a later job of its ID is left alone.
   */
  void cancel(Job job) {
    synchronized (lock) {
      if (pending.get(job.id) != job) {
        return;
      }
      send(line(Map.of("type", "cancel", "id", job.id)));
    }
  }

  GGenHealth health() throws InterruptedException {
    String id = UUID.randomUUID().toString();
    CompletableFuture<GGenHealth> query = new CompletableFuture<>();
    synchronized (lock) {
      checkOpen();
      queries.put(id, query);
    }
    send(line(Map.of("type", "health", "id", id)));
    try {
      return query.get();
    } catch (ExecutionException e) {
      throw (GGenException) e.getCause();
    } catch (InterruptedException e) {
      synchronized (lock) {
        queries.remove(id);
      }
      throw e;
    }
  }

  /** Ends the input, so the process cancels its jobs and exits, and waits for it. */
  void close() {
    synchronized (lock) {
      closing = true;
    }
    endInput();
    boolean interrupted = false;
    while (true) {
      try {
        done.get();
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

  boolean closed() {
    return done.isDone();
  }

  private static byte[] line(Map<String, String> message) {
    return withNewline(Json.bytes(message));
  }

  private static byte[] withNewline(byte[] line) {
    byte[] out = new byte[line.length + 1];
    System.arraycopy(line, 0, out, 0, line.length);
    out[line.length] = '\n';
    return out;
  }

  /** The end of what a process writes to stderr. */
  static final class Tail {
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
