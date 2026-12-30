package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import java.io.IOException;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.concurrent.CancellationException;
import java.util.concurrent.CompletionException;
import java.util.concurrent.ExecutionException;
import java.util.function.Consumer;
import java.util.regex.Pattern;

/**
 * A {@code ggen session} process, which {@link #open} downloads on first use. It lives until {@link
 * #close}.
 */
public final class GGen implements AutoCloseable {
  private static final Pattern NAME = Pattern.compile("^[a-z0-9-]{1,32}$");

  private final Session session;
  private final KeepAlive keepAlive = new KeepAlive();
  private final Moves moves = new Moves();

  private GGen(Session session) {
    this.session = session;
  }

  /** Opens a session with the defaults, as {@link #open(GGenOptions)}. */
  public static GGen open() throws InterruptedException {
    return open(new GGenOptions());
  }

  /**
   * Downloads the binary unless it is there and starts a session. An interrupt stops the start.
   *
   * @throws GGenException if the binary is unavailable or the session fails to start
   * @throws InterruptedException if the thread is interrupted
   */
  public static GGen open(GGenOptions options) throws InterruptedException {
    String mode = options.runpod != null ? "runpod" : options.url != null ? "url" : "local";
    Map<String, Boolean> set = new LinkedHashMap<>();
    set.put("url", options.url != null);
    set.put("apiKey", options.apiKey != null);
    set.put("modelDir", options.modelDirs != null);
    set.put("backend", options.backend != null);
    set.put("device", options.device != null);
    set.put("hfToken", options.hfToken != null);
    set.put("civitaiToken", options.civitaiToken != null);
    set.put("engine", options.engine != null);
    set.put("onProvision", options.onProvision != null);
    List<String> refused =
        switch (mode) {
          case "runpod" -> List.of("url", "modelDir", "backend", "device", "engine");
          case "url" ->
              List.of(
                  "modelDir",
                  "backend",
                  "device",
                  "hfToken",
                  "civitaiToken",
                  "engine",
                  "onProvision");
          default -> List.of("apiKey", "onProvision");
        };
    List<String> misplaced = new ArrayList<>();
    for (Map.Entry<String, Boolean> option : set.entrySet()) {
      if (option.getValue() && refused.contains(option.getKey())) {
        misplaced.add(option.getKey());
      }
    }
    if (!misplaced.isEmpty()) {
      String where =
          switch (mode) {
            case "runpod" -> "without runpod";
            case "url" -> "without url";
            default -> "with url or runpod";
          };
      throw GGenException.invalid(
          misplaced.get(0), String.join(", ", misplaced) + ": only " + where);
    }
    checkApiKey(options.apiKey);
    if (options.runpod != null) {
      checkRunpod(options.runpod);
    }

    boolean relay = !mode.equals("local");
    GGenBackend backend = relay ? Binaries.relayBackend(Binaries.platform()) : options.backend;
    Resolver.Resolved resolved = Resolver.resolve(options.binary(), backend);
    List<String> args = new ArrayList<>();
    Map<String, String> env = new HashMap<>(options.env);
    if (options.runpod != null) {
      runpodArgs(options, args, env);
    } else if (relay) {
      args.add("--url");
      args.add(options.url);
      if (options.apiKey != null) {
        env.put("GGEN_API_KEY", options.apiKey);
      }
    } else {
      options.localArgs(resolved.backend(), args, env);
    }
    if (options.outputTtl != null) {
      args.add("--output-ttl=" + options.outputTtl);
    }
    return new GGen(
        Session.start(resolved.path(), args, env, options.onProvision, options.runpod != null));
  }

  private static void runpodArgs(GGenOptions options, List<String> args, Map<String, String> env) {
    GGenRunpodOptions runpod = options.runpod;
    String name =
        runpod.name != null
            ? runpod.name
            : UUID.randomUUID().toString().replace("-", "").substring(0, 16);
    args.add("--runpod-name=" + name);
    for (String gpu : runpod.gpu) {
      args.add("--runpod-gpu=" + gpu);
    }
    if (runpod.containerDisk != null) {
      args.add("--runpod-container-disk=" + runpod.containerDisk);
    }
    if (runpod.unusedTimeout != null) {
      args.add("--runpod-unused-timeout=" + runpod.unusedTimeout);
    }
    if (runpod.apiKey != null) {
      env.put("RUNPOD_API_KEY", runpod.apiKey);
    }
    if (options.apiKey != null) {
      env.put("GGEN_API_KEY", options.apiKey);
    }
    if (options.hfToken != null) {
      env.put("HF_TOKEN", options.hfToken);
    }
    if (options.civitaiToken != null) {
      env.put("CIVITAI_TOKEN", options.civitaiToken);
    }
  }

  private static void checkName(String name, String field) {
    if (name == null || !NAME.matcher(name).matches()) {
      throw GGenException.invalid(field, field + ": expected 1 to 32 of a-z, 0-9 and -");
    }
  }

  private static void checkApiKey(String apiKey) {
    if (apiKey != null && apiKey.isEmpty()) {
      throw GGenException.invalid("apiKey", "apiKey: empty");
    }
  }

  private static void checkRunpod(GGenRunpodOptions runpod) {
    if (runpod.gpu == null
        || runpod.gpu.isEmpty()
        || runpod.gpu.stream().anyMatch(gpu -> gpu == null || gpu.isEmpty())) {
      throw GGenException.invalid("runpod.gpu", "runpod.gpu: expected GPU IDs");
    }
    if (runpod.name != null) {
      checkName(runpod.name, "runpod.name");
    }
    if (runpod.containerDisk != null && runpod.containerDisk < 1) {
      throw GGenException.invalid(
          "runpod.containerDisk", "runpod.containerDisk: expected an integer of at least 1");
    }
    if (runpod.unusedTimeout != null && runpod.unusedTimeout < 60) {
      throw GGenException.invalid(
          "runpod.unusedTimeout", "runpod.unusedTimeout: expected an integer of at least 60");
    }
  }

  /** Lists the instances with the defaults, as {@link #instances(GGenOptions)}. */
  public static List<GGenInstance> instances() throws InterruptedException {
    return instances(new GGenOptions());
  }

  /**
   * Lists the instances that sessions started on GPU clouds, as {@code ggen instances list}. It
   * takes the binaryDir, pruneBinaries, download and onDownload of {@code options}, and the API key
   * of its runpod.
   *
   * @throws GGenException if the binary is unavailable or the provider fails
   * @throws InterruptedException if the thread is interrupted
   */
  public static List<GGenInstance> instances(GGenOptions options) throws InterruptedException {
    return instancesCommand(List.of("list"), options);
  }

  /** Stops instances with the defaults, as {@link #stopInstances(List, boolean, GGenOptions)}. */
  public static List<GGenInstance> stopInstances(List<String> names, boolean force)
      throws InterruptedException {
    return stopInstances(names, force, new GGenOptions());
  }

  /**
   * Stops the instances of {@code names}, every one when it is null or empty, that no session or
   * job uses, or each of them with {@code force}, as {@code ggen instances stop}, and returns those
   * it stopped. It takes the options as {@link #instances(GGenOptions)}.
   *
   * @throws GGenException if a name is invalid, the binary is unavailable or the provider fails
   * @throws InterruptedException if the thread is interrupted
   */
  public static List<GGenInstance> stopInstances(
      List<String> names, boolean force, GGenOptions options) throws InterruptedException {
    List<String> args = new ArrayList<>(List.of("stop"));
    if (force) {
      args.add("--force");
    }
    args.add("--");
    if (names != null) {
      for (String name : names) {
        checkName(name, "names");
        args.add(name);
      }
    }
    return instancesCommand(args, options);
  }

  private static List<GGenInstance> instancesCommand(List<String> args, GGenOptions options)
      throws InterruptedException {
    Resolver.Resolved resolved =
        Resolver.resolve(options.binary(), Binaries.relayBackend(Binaries.platform()));
    Map<String, String> env = new HashMap<>(options.env);
    if (options.runpod != null && options.runpod.apiKey != null) {
      env.put("RUNPOD_API_KEY", options.runpod.apiKey);
    }
    List<String> command = new ArrayList<>(List.of("instances"));
    command.addAll(args);
    byte[] stdout = Binaries.run(resolved.path(), command, env);
    JsonNode list;
    try {
      list = Json.MAPPER.readTree(stdout);
    } catch (IOException e) {
      list = null;
    }
    if (list == null || !list.isArray()) {
      throw new GGenException(GGenErrorCode.PROCESS_EXITED, "unreadable instances: " + list);
    }
    List<GGenInstance> instances = new ArrayList<>();
    for (JsonNode instance : list) {
      instances.add(Json.convert(instance, GGenInstance.class));
    }
    return Collections.unmodifiableList(instances);
  }

  /**
   * Downloads the binary unless it is there and starts {@code ggen serve}. It returns once the
   * server listens. An interrupt stops the start.
   *
   * @throws GGenException if the binary is unavailable or the server fails to start
   * @throws InterruptedException if the thread is interrupted
   */
  public static GGenServer serve(GGenServeOptions options) throws InterruptedException {
    checkApiKey(options.apiKey);
    Resolver.Resolved resolved = Resolver.resolve(options.binary(), options.backend);
    List<String> args = new ArrayList<>();
    Map<String, String> env = new HashMap<>(options.env);
    options.localArgs(resolved.backend(), args, env);
    if (options.host != null) {
      args.add("--host");
      args.add(options.host);
    }
    if (options.port != null) {
      args.add("--port");
      args.add(options.port.toString());
    }
    if (options.apiKey != null) {
      env.put("GGEN_API_KEY", options.apiKey);
    }
    return GGenServer.start(resolved.path(), resolved.backend(), args, env);
  }

  /** Lists the devices with the defaults, as {@link #devices(GGenOptions)}. */
  public static List<GGenDevice> devices() throws InterruptedException {
    return devices(new GGenOptions());
  }

  /**
   * Lists the devices of the backends this machine can run, as {@code ggen devices}. It takes the
   * binaryDir, pruneBinaries, download and onDownload of {@code options}.
   */
  public static List<GGenDevice> devices(GGenOptions options) throws InterruptedException {
    return Resolver.listDevices(options.binary());
  }

  /**
   * Writes the binaries of the backends for the platform to the binaryDir and the weights of the
   * models to the model dirs, with the CPU binary of this machine, Metal on macOS arm64.
   */
  public static void bundle(GGenBundleOptions options) throws InterruptedException {
    String platform = Binaries.platform();
    bundle(options, null, Binaries.relayBackend(platform), null, null);
  }

  static void bundle(
      GGenBundleOptions o,
      Path runnerDir,
      GGenBackend runnerBackend,
      String releases,
      String engine)
      throws InterruptedException {
    if ((o.binaryDir == null) != (o.backends == null || o.backends.isEmpty())) {
      throw GGenException.invalid(
          o.binaryDir == null ? "binaryDir" : "backends", "binaryDir, backends: only together");
    }
    if (Thread.interrupted()) {
      throw new InterruptedException();
    }
    if (o.binaryDir != null) {
      String target = o.platform != null ? o.platform : Binaries.platform();
      placeBinaries(runnerDir, runnerBackend, releases, target, o.backends, o.binaryDir);
    }
    if (o.models.isEmpty()) {
      return;
    }
    GGenOptions options =
        new GGenOptions().binaryDir(runnerDir).backend(runnerBackend).releases(releases);
    if (engine != null) {
      options.engine(engine);
    }
    if (o.modelDirs != null) {
      options.modelDir(o.modelDirs.toArray(Path[]::new));
    }
    if (o.hfToken != null) {
      options.hfToken(o.hfToken);
    }
    if (o.civitaiToken != null) {
      options.civitaiToken(o.civitaiToken);
    }
    try (GGen g = open(options)) {
      for (GGenModel model : o.models) {
        GGenJobOptions jobOptions = new GGenJobOptions();
        if (o.onProgress != null) {
          jobOptions.onProgress(p -> o.onProgress.accept(new GGenBundleProgress(model.kind(), p)));
        }
        g.fetch(
            new GGenFetchRequest(model.kind()).components(model.components()).verify(o.verify),
            jobOptions);
      }
    }
  }

  /** Runs {@code ggen bundle} with the binary the runner resolves. */
  private static void placeBinaries(
      Path runnerDir,
      GGenBackend runnerBackend,
      String releases,
      String platform,
      List<GGenBackend> backends,
      Path binaryDir)
      throws InterruptedException {
    String base = releases != null ? releases : Binaries.RELEASES;
    Resolver.Resolved resolved =
        Resolver.resolve(new BinaryOptions(runnerDir, true, true, null, releases), runnerBackend);
    List<String> args = new ArrayList<>();
    args.add("bundle");
    args.add("--binary-dir");
    args.add(binaryDir.toString());
    args.add("--platform");
    args.add(platform);
    for (GGenBackend backend : backends) {
      args.add("--backend");
      args.add(backend.value());
    }
    args.add("--manifest");
    args.add(base + "/v" + GGenVersion.SERVER + "/" + Binaries.MANIFEST);
    try {
      Binaries.run(resolved.path(), args);
    } catch (GGenException e) {
      if (!e.exited) {
        throw e;
      }
      String message = e.getMessage();
      String tail = e.stderr() == null ? "" : e.stderr().strip();
      if (!tail.isEmpty()) {
        String[] lines = tail.split("\n");
        message = lines[lines.length - 1].strip();
        if (message.startsWith("Error: ")) {
          message = message.substring("Error: ".length());
        }
      }
      throw new GGenException(GGenErrorCode.BINARY_UNAVAILABLE, message, null, null, e.stderr());
    }
  }

  /** The backend the session runs. */
  public GGenBackend backend() {
    return session.backend();
  }

  /** The process ID of {@code ggen session}. */
  public long pid() {
    return session.pid();
  }

  /** Cancels unfinished jobs, removes unsaved outputs and waits for the process to exit. */
  @Override
  public void close() {
    session.close();
  }

  /** Runs a job and waits for it, as {@link #run(GGenRequest, GGenJobOptions)}. */
  public <R> R run(GGenRequest<R> request) throws InterruptedException {
    return run(request, new GGenJobOptions());
  }

  /**
   * Runs a job and waits for it. Several may run at once from several threads. An interrupt cancels
   * the job.
   *
   * @throws GGenException if the job fails or ends with the session
   * @throws CancellationException if the job was cancelled through {@link GGenJob#cancel}
   * @throws InterruptedException if the thread is interrupted
   */
  public <R> R run(GGenRequest<R> request, GGenJobOptions options) throws InterruptedException {
    GGenJob<R> job = submit(request, options);
    try {
      return job.get();
    } catch (InterruptedException e) {
      job.cancel(true);
      throw e;
    } catch (ExecutionException e) {
      throw rethrow(e.getCause());
    }
  }

  /** Submits a job, as {@link #submit(GGenRequest, GGenJobOptions)}. */
  public <R> GGenJob<R> submit(GGenRequest<R> request) {
    return submit(request, new GGenJobOptions());
  }

  /**
   * Submits a job and returns at once. The job fails with a {@link GGenException}; {@link
   * GGenJob#cancel} cancels it. The JVM stays alive until the job ends.
   */
  public <R> GGenJob<R> submit(GGenRequest<R> request, GGenJobOptions options) {
    String id =
        options.id() == null || options.id().isEmpty()
            ? UUID.randomUUID().toString()
            : options.id();
    GGenJob<R> job = new GGenJob<>(id);
    Session.Job submitted;
    try {
      if (!wellFormed(id)) {
        throw GGenException.invalid("id", "id: not UTF-8");
      }
      ObjectNode encoded = request.encode();
      GGenRequest.checkFinite(encoded);
      submitted = session.submit(id, GGenRequest.absolutePaths(encoded));
    } catch (GGenException e) {
      job.completeExceptionally(e);
      return job;
    }
    job.onCancel(() -> session.cancel(submitted));
    keepAlive.hold();
    job.whenComplete((r, e) -> keepAlive.release());
    Thread.ofVirtual()
        .name("ggen-job-" + id)
        .start(() -> dispatch(submitted, job, request, options));
    return job;
  }

  /** Downloads the default weights of {@code kind} without running the model, and waits for it. */
  public void fetch(String kind) throws InterruptedException {
    fetch(new GGenFetchRequest(kind), new GGenJobOptions());
  }

  /** Downloads the weights {@code request} names, as {@link #run}. */
  public void fetch(GGenFetchRequest request) throws InterruptedException {
    fetch(request, new GGenJobOptions());
  }

  /** Downloads the weights {@code request} names, as {@link #run}. */
  public void fetch(GGenFetchRequest request, GGenJobOptions options) throws InterruptedException {
    run(request, options);
  }

  /**
   * Returns the backend, the device that runs jobs, the devices with their free memory, and the
   * loaded model.
   */
  public GGenHealth health() throws InterruptedException {
    return session.health();
  }

  private <R> void dispatch(
      Session.Job submitted, GGenJob<R> job, GGenRequest<R> request, GGenJobOptions options) {
    Consumer<GGenProgress> onProgress = options.onProgress();
    Consumer<GGenLogRecord> onLog = options.onLog();
    Throwable failure = null;
    while (true) {
      Session.Item item;
      try {
        item = submitted.items.take();
      } catch (InterruptedException e) {
        continue;
      }
      if (item instanceof Session.Event(JsonNode e)) {
        if (job.isDone() || failure != null) {
          continue;
        }
        try {
          switch (String.valueOf(Json.text(e, "type"))) {
            case "status" -> {
              if (onProgress != null) {
                JsonNode position = e.get("queuePosition");
                JsonNode fraction = e.get("fraction");
                onProgress.accept(
                    new GGenProgress(
                        Json.text(e, "status"),
                        position != null && position.isInt() ? position.asInt() : null,
                        fraction != null && fraction.isNumber() ? fraction.asDouble() : null));
              }
            }
            case "log" -> {
              if (onLog != null && e.has("record")) {
                onLog.accept(Json.convert(e.get("record"), GGenLogRecord.class));
              }
            }
            default -> {}
          }
        } catch (Throwable t) {
          failure = t;
          session.cancel(submitted);
        }
        continue;
      }
      Session.End end = (Session.End) item;
      if (failure != null) {
        job.completeExceptionally(failure);
      } else if (end.succeeded() != null) {
        try {
          job.complete(request.decode(result(end.succeeded())));
        } catch (RuntimeException e) {
          job.completeExceptionally(e);
        }
      } else if (end.cancelled()) {
        job.completeExceptionally(
            new GGenException(GGenErrorCode.CANCELLED, "job " + submitted.id + " was cancelled"));
      } else {
        job.completeExceptionally(end.error());
      }
      return;
    }
  }

  private GGenResult result(JsonNode event) {
    Map<String, GGenOutput> outputs = new LinkedHashMap<>();
    JsonNode list = event.get("outputs");
    if (list != null && list.isArray()) {
      for (JsonNode o : list) {
        GGenOutput output = output(o);
        outputs.put(output.name(), output);
      }
    }
    JsonNode request = event.get("request");
    return new GGenResult(
        outputs, request instanceof ObjectNode object ? object : Json.MAPPER.createObjectNode());
  }

  private GGenOutput output(JsonNode o) {
    String name = Json.text(o, "name");
    String type = Json.text(o, "type");
    String mediaType = Json.text(o, "mediaType");
    long size = o.path("size").asLong();
    String sha256 = Json.text(o, "sha256");
    String file = Json.text(o, "file");
    Path origin = file == null ? null : Path.of(file);
    int width = o.path("width").asInt();
    int height = o.path("height").asInt();
    if (type == null) {
      throw new GGenException(GGenErrorCode.INTERNAL, "output " + name + " has no type");
    }
    return switch (type) {
      case "image" -> new GGenImage(name, mediaType, size, sha256, origin, moves, width, height);
      case "audio" ->
          new GGenAudio(
              name,
              mediaType,
              size,
              sha256,
              origin,
              moves,
              o.path("sampleRate").asInt(),
              o.path("channels").asInt());
      case "video" -> {
        JsonNode audio = o.get("audio");
        yield new GGenVideo(
            name,
            mediaType,
            size,
            sha256,
            origin,
            moves,
            width,
            height,
            o.path("fps").asDouble(),
            o.path("count").asInt(),
            audio != null && audio.isObject() ? Json.convert(audio, GGenAudioTrack.class) : null);
      }
      case "transcript" -> new GGenTranscript(name, mediaType, size, sha256, origin, moves);
      case "beats" -> new GGenBeats(name, mediaType, size, sha256, origin, moves);
      case "raster" ->
          new GGenRaster(
              name,
              mediaType,
              size,
              sha256,
              origin,
              moves,
              width,
              height,
              o.path("channels").asInt(),
              Json.text(o, "dtype"),
              Json.text(o, "byteOrder"),
              Json.text(o, "layout"),
              o.hasNonNull("count") ? o.get("count").asInt() : null,
              o.hasNonNull("fps") ? o.get("fps").asDouble() : null);
      case "intrinsics" -> new GGenIntrinsics(name, mediaType, size, sha256, origin, moves);
      case "embedding" -> new GGenEmbedding(name, mediaType, size, sha256, origin, moves);
      case "detections" -> new GGenDetections(name, mediaType, size, sha256, origin, moves);
      case "shots" -> new GGenShots(name, mediaType, size, sha256, origin, moves);
      case "tracks" -> new GGenTracks(name, mediaType, size, sha256, origin, moves);
      case "poses" -> new GGenPoses(name, mediaType, size, sha256, origin, moves);
      case "faces" -> new GGenFaces(name, mediaType, size, sha256, origin, moves);
      case "caption" -> new GGenCaption(name, mediaType, size, sha256, origin, moves);
      case "classes" -> new GGenClasses(name, mediaType, size, sha256, origin, moves);
      case "trajectories" -> new GGenTrajectories(name, mediaType, size, sha256, origin, moves);
      case "cameras" -> new GGenCameras(name, mediaType, size, sha256, origin, moves);
      case "images" -> {
        List<GGenImage> items = new ArrayList<>();
        JsonNode list = o.get("items");
        if (list != null && list.isArray()) {
          for (JsonNode item : list) {
            items.add(
                new GGenImage(
                    name + "/" + items.size(),
                    mediaType,
                    item.path("size").asLong(),
                    Json.text(item, "sha256"),
                    Path.of(item.path("file").asText()),
                    moves,
                    width,
                    height));
          }
        }
        yield new GGenImages(
            name,
            mediaType,
            o.path("count").asInt(),
            width,
            height,
            o.path("fps").asDouble(),
            items);
      }
      default ->
          throw new GGenException(
              GGenErrorCode.INTERNAL, "output " + name + " of unknown type " + type);
    };
  }

  /** Whether {@code s} has no unpaired surrogate, so it encodes as UTF-8. */
  private static boolean wellFormed(String s) {
    for (int i = 0; i < s.length(); i++) {
      char c = s.charAt(i);
      if (Character.isHighSurrogate(c)) {
        if (i + 1 >= s.length() || !Character.isLowSurrogate(s.charAt(i + 1))) {
          return false;
        }
        i++;
      } else if (Character.isLowSurrogate(c)) {
        return false;
      }
    }
    return true;
  }

  static RuntimeException rethrow(Throwable cause) {
    if (cause instanceof RuntimeException e) {
      return e;
    }
    if (cause instanceof Error e) {
      throw e;
    }
    return new CompletionException(cause);
  }
}
