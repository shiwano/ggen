package io.github.shiwano.ggen;

import static io.github.shiwano.ggen.Support.expectCode;
import static io.github.shiwano.ggen.Support.failure;
import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.io.InputStream;
import java.net.ServerSocket;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.PosixFilePermissions;
import java.time.Duration;
import java.time.Instant;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.concurrent.CancellationException;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicReference;
import org.junit.jupiter.api.Assumptions;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

class GGenTest {
  @TempDir Path temp;

  private static Krea2ImageGenerate image(long seed) {
    return new Krea2ImageGenerate()
        .inputs(
            new Krea2ImageGenerate.Inputs()
                .prompt("A white ceramic teapot.")
                .width(256)
                .height(256)
                .seed(seed));
  }

  private static Krea2ImageGenerate image(long seed, int steps) {
    var request = image(seed);
    request.inputs().steps(steps);
    return request;
  }

  private static StableAudioAudioGenerate rain() {
    return new StableAudioAudioGenerate()
        .inputs(new StableAudioAudioGenerate.Inputs().prompt("Rain.").steps(1000));
  }

  private static void await(CountDownLatch latch) throws InterruptedException {
    assertTrue(latch.await(30, TimeUnit.SECONDS), "timed out");
  }

  @Test
  void outputsCanBeReadStreamedAndSavedAndUnsavedOnesGoAtClose() throws Exception {
    GGen g = Support.openFake(temp);
    Path out = temp.resolve("out");
    var first = g.run(image(1), new GGenJobOptions().id("kept"));
    var second = g.run(image(2));
    byte[] data = first.image().bytes();
    assertEquals(first.image().size(), data.length);
    try (InputStream stream = first.image().open()) {
      assertArrayEquals(data, stream.readAllBytes());
    }

    Path saved = out.resolve("nested/teapot.png");
    first.image().save(saved);
    assertEquals(saved, first.image().path());
    var again = g.run(image(1), new GGenJobOptions().id("kept"));
    assertEquals(saved, again.image().path());
    Path moved = out.resolve("moved.png");
    again.image().save(moved);
    assertEquals(moved, first.image().path());

    var other = g.run(image(3));
    Path overwritten = out.resolve("overwritten.png");
    other.image().save(overwritten);
    first.image().save(overwritten);
    assertThrows(IllegalStateException.class, () -> other.image().path());

    Path unsaved = second.image().path();
    g.close();
    assertFalse(Files.exists(unsaved), unsaved + " outlived close");
    assertTrue(Files.exists(overwritten));
  }

  @Test
  void aJobAndItsUnsavedOutputsGoAfterOutputTtl() throws Exception {
    try (GGen g = GGen.open(Support.fakeOptions(temp).outputTtl(2))) {
      var kept = g.run(image(1), new GGenJobOptions().id("kept")).image();
      Path saved = temp.resolve("teapot.png");
      kept.save(saved);
      Path unsaved = g.run(image(1), new GGenJobOptions().id("unsaved")).image().path();
      long deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(30);
      while (Files.exists(unsaved)) {
        assertTrue(System.nanoTime() < deadline, unsaved + " outlived outputTtl");
        Thread.sleep(50);
      }
      assertEquals(saved, kept.path());
      assertTrue(Files.exists(saved));
      Path again = g.run(image(1), new GGenJobOptions().id("kept")).image().path();
      assertFalse(saved.equals(again));
    }
  }

  @Test
  void jobsRunConcurrentlyAndReportStatusAndProgress() throws Exception {
    try (GGen g = Support.openFake(temp)) {
      List<GGenProgress> seen = Collections.synchronizedList(new ArrayList<>());
      var speech =
          g.submit(
              new Qwen3TtsAudioSpeech()
                  .inputs(
                      new Qwen3TtsAudioSpeech.Inputs()
                          .prompt("Hello.")
                          .references(
                              GGenInputs.voiceReference(
                                  Support.MEDIA.resolve("voice.wav").toString()))));
      var res = g.run(image(1, 40), new GGenJobOptions().onProgress(seen::add));
      assertEquals(256, res.image().width());
      assertEquals(1, speech.get().audio().channels());
      assertEquals("queued", seen.get(0).status());
      assertTrue(
          seen.stream().anyMatch(p -> p.status().equals("running") && p.fraction() != null),
          "no running fraction in " + seen);
    }
  }

  @Test
  void anEmptyIdIsARandomOne() throws Exception {
    try (GGen g = Support.openFake(temp)) {
      assertEquals(256, g.run(image(1), new GGenJobOptions().id("")).image().width());
      assertEquals(256, g.run(image(2), new GGenJobOptions().id("")).image().width());
    }
  }

  @Test
  void generateFromThreads() throws Exception {
    try (GGen g = Support.openFake(temp)) {
      List<Thread> threads = new ArrayList<>();
      List<Throwable> errors = Collections.synchronizedList(new ArrayList<>());
      for (int i = 0; i < 3; i++) {
        long seed = i;
        threads.add(
            Thread.ofVirtual()
                .start(() -> {
                  try {
                    assertEquals(256, g.run(image(seed)).image().width());
                  } catch (Throwable t) {
                    errors.add(t);
                  }
                }));
      }
      for (Thread thread : threads) {
        thread.join();
      }
      assertEquals(List.of(), errors);
    }
  }

  @Test
  void anInterruptCancelsTheJob() throws Exception {
    try (GGen g = Support.openFake(temp)) {
      Thread caller = Thread.currentThread();
      String id = "interrupted";
      assertThrows(
          InterruptedException.class,
          () ->
              g.run(
                  rain(),
                  new GGenJobOptions()
                      .id(id)
                      .onProgress(p -> {
                        if (p.fraction() != null) {
                          caller.interrupt();
                        }
                      })));
      assertFalse(Thread.interrupted());
      assertNotNull(g.run(image(1)).image());
      expectCode(GGenErrorCode.CANCELLED, () -> waitForTheEnd(g, rain(), id));

      Thread.currentThread().interrupt();
      assertThrows(InterruptedException.class, () -> g.run(image(1)));
    }
  }

  @Test
  void cancellingAJobFailsItWithACancellation() throws Exception {
    try (GGen g = Support.openFake(temp)) {
      CompletableFuture<GGenJob<?>> submitted = new CompletableFuture<>();
      GGenJob<StableAudioAudioGenerate.Result> job =
          g.submit(
              rain(),
              new GGenJobOptions()
                  .onProgress(p -> {
                    if (p.fraction() != null) {
                      submitted.join().cancel(true);
                    }
                  }));
      submitted.complete(job);
      assertInstanceOf(CancellationException.class, failure(job));
      assertTrue(job.isCancelled());
      assertNotNull(g.run(image(1)).image());
    }
  }

  /** Resubmits {@code id} until the session has ended its job, and returns its outcome. */
  private static void waitForTheEnd(GGen g, StableAudioAudioGenerate request, String id)
      throws InterruptedException {
    Instant deadline = Instant.now().plusSeconds(10);
    while (true) {
      try {
        g.run(request, new GGenJobOptions().id(id));
        return;
      } catch (GGenException e) {
        if (e.code() != GGenErrorCode.JOB_CONFLICT) {
          throw e;
        }
      }
      assertTrue(Instant.now().isBefore(deadline), "job " + id + " still runs");
      Thread.sleep(20);
    }
  }

  @Test
  void closeCancelsRunningJobs() throws Exception {
    GGen g = Support.openFake(temp);
    CountDownLatch running = new CountDownLatch(1);
    var job =
        g.submit(
            rain(),
            new GGenJobOptions()
                .onProgress(p -> {
                  if (p.fraction() != null) {
                    running.countDown();
                  }
                }));
    await(running);
    g.close();
    expectCode(GGenErrorCode.CANCELLED, failure(job));
    g.close();
    expectCode(GGenErrorCode.PROCESS_EXITED, () -> g.run(image(1)));
  }

  @Test
  void aProcessThatDiedFailsJobsWithProcessExitedAndItsStderr() throws Exception {
    try (GGen g = Support.openFake(temp)) {
      CountDownLatch running = new CountDownLatch(1);
      var job =
          g.submit(
              rain(),
              new GGenJobOptions()
                  .onProgress(p -> {
                    if (p.fraction() != null) {
                      running.countDown();
                    }
                  }));
      await(running);
      ProcessHandle.of(g.pid()).orElseThrow().destroyForcibly();
      GGenException during = expectCode(GGenErrorCode.PROCESS_EXITED, failure(job));
      GGenException after = expectCode(GGenErrorCode.PROCESS_EXITED, () -> g.run(image(1)));
      assertEquals(during.stderr(), after.stderr());
    }
  }

  @Test
  void aJobIdResubmittedWhileRunningIsAConflict() throws Exception {
    try (GGen g = Support.openFake(temp)) {
      CountDownLatch started = new CountDownLatch(1);
      var job =
          g.submit(
              image(1, 10), new GGenJobOptions().id("same").onProgress(p -> started.countDown()));
      await(started);
      expectCode(
          GGenErrorCode.JOB_CONFLICT, () -> g.run(image(1), new GGenJobOptions().id("same")));
      assertNotNull(job.get().image());
    }
  }

  @Test
  void aJobIdThatIsNotUtf8IsRefusedBeforeSending() throws Exception {
    try (GGen g = Support.openFake(temp)) {
      GGenException e =
          expectCode(
              GGenErrorCode.INPUT_INVALID,
              () -> g.run(image(1), new GGenJobOptions().id("\uD800")));
      assertEquals("id", e.field());
    }
  }

  @Test
  void aResultIsTheTypeOfItsKindAndFormats() throws Exception {
    try (GGen g = Support.openFake(temp)) {
      var video =
          new Ltx2VideoGenerate()
              .inputs(
                  new Ltx2VideoGenerate.Inputs().prompt("Steam.").width(64).height(64).length(9));
      var webm = g.run(video);
      assertNotNull(webm.video());
      assertNull(webm.frames());
      assertNull(webm.image());
      assertNull(webm.audio());

      var frames = g.run(video.formats(GGenVideoFormats.images(GGenImageFormat.PNG)));
      assertNull(frames.video());
      assertEquals(9, frames.frames().items().size());
      assertEquals(GGenImageFormat.PNG, frames.request().formats().images());
      assertNotNull(frames.request().inputs().seed());
      assertTrue(frames.request().inputs().steps() > 0);

      var frame = g.run(video.formats(GGenVideoFormats.image(GGenImageFormat.PNG, 3)));
      assertNull(frame.frames());
      assertEquals("image/png", frame.image().mediaType());
      assertEquals(3, frame.request().formats().frame());

      var beside = g.run(video.formats(GGenVideoFormats.video(GGenVideoFormat.WEBM, 0, -1)));
      assertEquals(9, beside.video().count());
      assertEquals(2, beside.frames().items().size());
      assertEquals(List.of(0, 8), beside.request().formats().frames());

      var audio = g.run(video.formats(GGenVideoFormats.audio(GGenAudioFormat.WAV)));
      assertNull(audio.video());
      assertEquals("audio/wav", audio.audio().mediaType());
    }
  }

  @Test
  void aProgressCallbackRunsOnAThreadOfTheJobAndMayGenerate() throws Exception {
    try (GGen g = Support.openFake(temp)) {
      AtomicReference<Krea2ImageGenerate.Result> nested = new AtomicReference<>();
      AtomicReference<Throwable> nestedError = new AtomicReference<>();
      g.run(
          image(1),
          new GGenJobOptions()
              .onProgress(p -> {
                if (p.status().equals("running")
                    && nested.get() == null
                    && nestedError.get() == null) {
                  try {
                    nested.set(g.run(image(2)));
                  } catch (Throwable t) {
                    nestedError.set(t);
                  }
                }
              }));
      assertNull(nestedError.get());
      assertNotNull(nested.get().image());
    }
  }

  @Test
  void aProgressCallbackThatThrowsFailsAndCancelsOnlyItsOwnJob() throws Exception {
    try (GGen g = Support.openFake(temp)) {
      IllegalStateException thrown = new IllegalStateException("callback");
      Throwable e =
          assertThrows(
              IllegalStateException.class,
              () ->
                  g.run(
                      rain(),
                      new GGenJobOptions()
                          .id("threw")
                          .onProgress(p -> {
                            if (p.fraction() != null) {
                              throw thrown;
                            }
                          })));
      assertSame(thrown, e);
      assertNotNull(g.run(image(1)).image());
      expectCode(GGenErrorCode.CANCELLED, () -> waitForTheEnd(g, rain(), "threw"));
    }
  }

  @Test
  void aRequestOverTheSessionLineLimitIsRefusedBeforeSending() throws Exception {
    try (GGen g = Support.openFake(temp)) {
      var big = image(1);
      big.inputs().prompt("a".repeat(17 << 20));
      expectCode(GGenErrorCode.PAYLOAD_TOO_LARGE, () -> g.run(big));
      assertNotNull(g.run(image(1)).image());
    }
  }

  @Test
  void rawRequestsTakeMediaPaths() throws Exception {
    try (GGen g = Support.openFake(temp)) {
      GGenResult res =
          g.run(
              new GGenRawRequest("qwen3_tts/audio.speech")
                  .inputs(
                      Map.of(
                          "prompt",
                          "Hello.",
                          "references",
                          List.of(Map.of("audio", Support.MEDIA.resolve("voice.wav"))))));
      assertEquals(1, ((GGenAudio) res.get("audio")).channels());
      assertEquals("qwen3_tts/audio.speech", res.request().get("kind").asText());
    }
  }

  @Test
  void videoInputsEncodeAFileOrFrames() throws Exception {
    List<GGenVideoInput> inputs =
        List.of(
            GGenInputs.video("clip.webm"),
            GGenInputs.frames(List.of(GGenInputs.media("0.png"), GGenInputs.media("1.png")), 29.97),
            GGenInputs.frames(
                List.of(GGenInputs.media("0.png")), 12, GGenInputs.media("voice.wav")));
    String json = Json.MAPPER.writeValueAsString(inputs);
    assertEquals(
        "[{\"path\":\"clip.webm\"},{\"frames\":[{\"path\":\"0.png\"},{\"path\":\"1.png\"}],\"fps\":29.97},"
            + "{\"frames\":[{\"path\":\"0.png\"}],\"fps\":12.0,\"audio\":{\"path\":\"voice.wav\"}}]",
        json);
    assertEquals(inputs, List.of(Json.MAPPER.readValue(json, GGenVideoInput[].class)));
  }

  @Test
  void relativeMediaPathsAreSentAbsolute() {
    var request =
        GGenRequest.absolutePaths(
            new GGenRawRequest("ltx2/video.generate")
                .inputs(Map.of("images", List.of("a/../teapot.png")))
                .encode());
    assertEquals(
        Path.of("teapot.png").toAbsolutePath().toString(),
        request.get("inputs").get("images").get(0).get("path").asText());
  }

  @Test
  void theRequestOfAResultHasTheUploadOfEachMediaInput() throws Exception {
    try (GGen g = Support.openFake(temp)) {
      var res =
          g.run(
              new Qwen3TtsAudioSpeech()
                  .inputs(
                      new Qwen3TtsAudioSpeech.Inputs()
                          .prompt("Hello.")
                          .references(
                              GGenInputs.voiceReference(Support.MEDIA.resolve("voice.wav")))));
      List<GGenVoiceReference> references = res.request().inputs().references();
      assertEquals(1, references.size());
      GGenMedia audio = references.get(0).audio();
      assertNull(audio.path());
      assertTrue(audio.upload().startsWith("sha256:"), audio.upload());
    }
  }

  @Test
  void bundleTakesBinaryDirAndBackendsTogether() {
    GGenException binaryDir =
        expectCode(
            GGenErrorCode.INPUT_INVALID,
            () -> GGen.bundle(new GGenBundleOptions().binaryDir(temp)));
    assertEquals("backends", binaryDir.field());
    assertEquals("binaryDir, backends: only together", binaryDir.getMessage());
    GGenException backends =
        expectCode(
            GGenErrorCode.INPUT_INVALID,
            () -> GGen.bundle(new GGenBundleOptions().backends(GGenBackend.CPU)));
    assertEquals("binaryDir", backends.field());
  }

  @Test
  void downloadFalseFetchesNoWeights() throws Exception {
    try (GGen g = GGen.open(Support.fakeOptions(temp).download(false))) {
      expectCode(GGenErrorCode.MODEL_UNAVAILABLE, () -> g.run(image(1)));
    }
  }

  @Test
  void deviceSelectsTheIndexOfADeviceOfTheBackend() throws Exception {
    GGen.open(Support.fakeOptions(temp.resolve("first")).device(0)).close();
    GGenException e =
        assertThrows(
            GGenException.class,
            () -> GGen.open(Support.fakeOptions(temp.resolve("second")).device(1)));
    assertTrue(e.getMessage().contains("unavailable device index"), e.getMessage());
  }

  @Test
  void optionsOfALocalSessionAreRefusedWithUrlAndApiKeyWithoutIt() throws Exception {
    Path bin = Support.testBinaryDir(temp.resolve("bin"));
    GGenException relay =
        expectCode(
            GGenErrorCode.INPUT_INVALID,
            () ->
                GGen.open(
                    new GGenOptions()
                        .binaryDir(bin)
                        .url("http://127.0.0.1:1")
                        .device(1)
                        .backend(GGenBackend.CPU)
                        .modelDir(temp)));
    assertEquals("modelDir", relay.field());
    assertEquals("modelDir, backend, device: only without url", relay.getMessage());
    GGenException local =
        expectCode(
            GGenErrorCode.INPUT_INVALID,
            () -> GGen.open(new GGenOptions().binaryDir(bin).apiKey("secret")));
    assertEquals("apiKey", local.field());
  }

  @Test
  void healthReportsTheDeviceAndTheLoadedModelAndFailsOnceClosed() throws Exception {
    GGen g = Support.openFake(temp);
    GGenHealth idle = g.health();
    assertEquals(GGenBackend.CPU, idle.backend());
    assertEquals(0, idle.device());
    assertNull(idle.loaded());
    assertEquals(GGenBackend.CPU, g.backend());
    g.run(image(1));
    assertEquals("krea2", g.health().loaded().family());
    g.close();
    assertThrows(GGenException.class, g::health);
  }

  @Test
  void fetchDownloadsTheWeightsOfAKind() throws Exception {
    try (GGen g = Support.openFake(temp)) {
      g.fetch("krea2/image.generate");
      GGenException e = expectCode(GGenErrorCode.UNSUPPORTED, () -> g.fetch("nope"));
      assertEquals("model.kind", e.field());
    }
  }

  @Test
  void aMissingBinaryWithDownloadFalseIsBinaryUnavailable() {
    for (GGenBackend backend : new GGenBackend[] {GGenBackend.CPU, null}) {
      expectCode(
          GGenErrorCode.BINARY_UNAVAILABLE,
          () ->
              GGen.open(
                  new GGenOptions()
                      .binaryDir(Files.createTempDirectory(temp, "empty"))
                      .backend(backend)
                      .download(false)));
    }
  }

  private Path scriptBinary(String body) throws IOException {
    Path dir = Files.createTempDirectory(temp, "script");
    Path exe =
        Binaries.executable(dir.resolve(GGenVersion.SERVER), Binaries.platform(), GGenBackend.CPU);
    Files.createDirectories(exe.getParent());
    Files.writeString(
        exe,
        "#!/bin/sh\n[ \"$1\" = --version ] && { echo \"ggen "
            + GGenVersion.SERVER
            + "\"; exit; }\n"
            + body);
    Files.setPosixFilePermissions(exe, PosixFilePermissions.fromString("rwxr-xr-x"));
    return dir;
  }

  @Test
  void anEventOfTheWrongTypesFailsWhatWaitsForIt() throws Exception {
    Assumptions.assumeFalse(Binaries.isWindows(), "a shell script binary");
    Path unready =
        scriptBinary(
            "echo '{\"type\":\"ready\",\"health\":{\"backend\":1}}'\nexec cat >/dev/null\n");
    expectCode(
        GGenErrorCode.INTERNAL,
        () -> GGen.open(new GGenOptions().binaryDir(unready).backend(GGenBackend.CPU)));
    Path dir =
        scriptBinary(
            """
            echo '{"type":"ready","health":{"backend":"cpu"}}'
            while read -r line; do
              id=$(printf '%s' "$line" | sed 's/.*"id":"\\([^"]*\\)".*/\\1/')
              case "$line" in
                *'"type":"health"'*) echo "{\\"type\\":\\"health\\",\\"id\\":\\"$id\\",\\"health\\":1}" ;;
                *'"type":"submit"'*) echo "{\\"type\\":\\"failed\\",\\"id\\":\\"$id\\",\\"log\\":[1]}" ;;
              esac
            done
            """);
    try (GGen g =
        GGen.open(new GGenOptions().binaryDir(dir).backend(GGenBackend.CPU).download(false))) {
      expectCode(GGenErrorCode.INTERNAL, g::health);
      expectCode(GGenErrorCode.INTERNAL, () -> g.run(rain(), new GGenJobOptions().id("log")));
      expectCode(GGenErrorCode.INTERNAL, () -> g.run(rain(), new GGenJobOptions().id("log")));
    }
  }

  @Test
  void anInterruptedStartEndsTheProcess() throws Exception {
    Assumptions.assumeFalse(Binaries.isWindows(), "a shell script binary");
    Path pidFile = temp.resolve("pid");
    Path dir = scriptBinary("echo $$ > '" + pidFile + "'\nexec sleep 30\n");
    AtomicReference<Throwable> outcome = new AtomicReference<>();
    Thread thread =
        Thread.ofPlatform()
            .start(() -> {
              try {
                GGen.open(new GGenOptions().binaryDir(dir).backend(GGenBackend.CPU)).close();
              } catch (Throwable t) {
                outcome.set(t);
              }
            });
    Instant deadline = Instant.now().plusSeconds(10);
    while (!Files.exists(pidFile) || Files.readString(pidFile).isBlank()) {
      assertTrue(Instant.now().isBefore(deadline), "the process did not start");
      Thread.sleep(20);
    }
    thread.interrupt();
    thread.join();
    assertInstanceOf(InterruptedException.class, outcome.get());
    long pid = Long.parseLong(Files.readString(pidFile).strip());
    assertFalse(
        ProcessHandle.of(pid).map(ProcessHandle::isAlive).orElse(false),
        "process " + pid + " still runs");
  }

  @Test
  void aBinaryDirThatIsAFileIsBinaryUnavailable() throws Exception {
    Path file = Files.writeString(temp.resolve("file"), "");
    expectCode(
        GGenErrorCode.BINARY_UNAVAILABLE,
        () -> GGen.open(new GGenOptions().binaryDir(file).backend(GGenBackend.CPU)));
  }

  @Test
  void aSessionThatFailsToStartReportsItsError() throws Exception {
    int port;
    try (ServerSocket socket = new ServerSocket(0)) {
      port = socket.getLocalPort();
    }
    Path bin = Support.testBinaryDir(temp.resolve("bin"));
    assertThrows(
        GGenException.class,
        () -> GGen.open(new GGenOptions().binaryDir(bin).url("http://127.0.0.1:" + port)));
  }

  @Test
  void urlRelaysJobsToAServerWithTheApiKey() throws Exception {
    Path models = Files.createDirectories(temp.resolve("models"));
    try (var served =
        new Support.Served(
            List.of("--engine", "fake", "--model-dir", models.toString()),
            Map.of("GGEN_API_KEY", "secret"))) {
      Path bin = Support.testBinaryDir(temp.resolve("bin"));
      try (GGen g =
          GGen.open(
              new GGenOptions()
                  .binaryDir(bin)
                  .url(served.url())
                  .apiKey("secret")
                  .download(false))) {
        assertEquals(256, g.run(image(1)).image().height());
        assertEquals("krea2", g.health().loaded().family());
      }
      assertThrows(
          GGenException.class,
          () -> GGen.open(new GGenOptions().binaryDir(bin).url(served.url()).apiKey("wrong")));
    }
  }

  @Test
  void anUnknownKindIsRejected() throws Exception {
    try (GGen g = Support.openFake(temp)) {
      assertThrows(
          GGenException.class,
          () -> g.run(new GGenRawRequest("constructor").inputs(Map.of("prompt", "x"))));
    }
  }

  @Test
  void theCallersApiKeyIsNotPassedOn() throws Exception {
    assertEquals("secret", System.getenv("GGEN_API_KEY"));
    Path bin = Support.testBinaryDir(temp.resolve("bin"));
    Path models = Files.createDirectories(temp.resolve("models"));
    var options =
        new GGenServeOptions()
            .binaryDir(bin)
            .modelDir(models)
            .backend(GGenBackend.CPU)
            .engine("fake");
    try (GGenServer open = GGen.serve(options)) {
      GGen.open(new GGenOptions().binaryDir(bin).url(open.url())).close();
    }
    try (GGenServer keyed = GGen.serve(options.apiKey("secret"))) {
      var error =
          assertThrows(
              GGenException.class,
              () -> GGen.open(new GGenOptions().binaryDir(bin).url(keyed.url())));
      assertEquals(GGenErrorCode.UNAUTHORIZED, error.code());
    }
  }

  @Test
  void anEmptyApiKeyStartsNoServer() throws Exception {
    Path bin = Support.testBinaryDir(temp.resolve("bin"));
    GGenException refused =
        assertThrows(
            GGenException.class,
            () ->
                GGen.serve(
                    new GGenServeOptions()
                        .binaryDir(bin)
                        .modelDir(Files.createDirectories(temp.resolve("models")))
                        .backend(GGenBackend.CPU)
                        .engine("fake")
                        .apiKey("")));
    assertEquals(GGenErrorCode.INPUT_INVALID, refused.code());
    assertEquals("apiKey", refused.field());
  }

  @Test
  void serveStartsAServerThatUrlRelaysToAndCloseEndsIt() throws Exception {
    Path bin = Support.testBinaryDir(temp.resolve("bin"));
    GGenServer server =
        GGen.serve(
            new GGenServeOptions()
                .binaryDir(bin)
                .modelDir(Files.createDirectories(temp.resolve("models")))
                .backend(GGenBackend.CPU)
                .engine("fake")
                .host("0.0.0.0")
                .apiKey("secret"));
    try {
      assertEquals(GGenBackend.CPU, server.backend());
      assertEquals("0.0.0.0", server.host());
      assertEquals("http://127.0.0.1:" + server.port(), server.url());
      try (GGen g =
          GGen.open(new GGenOptions().binaryDir(bin).url(server.url()).apiKey("secret"))) {
        assertEquals(256, g.run(image(1)).image().height());
      }
    } finally {
      server.close();
    }
    server.exited().get();
    assertFalse(ProcessHandle.of(server.pid()).map(ProcessHandle::isAlive).orElse(false));
  }

  @Test
  void aServerThatFailsToStartReportsItsError() throws Exception {
    Path bin = Support.testBinaryDir(temp.resolve("bin"));
    GGenException e =
        expectCode(
            GGenErrorCode.PROCESS_EXITED,
            () ->
                GGen.serve(
                    new GGenServeOptions()
                        .binaryDir(bin)
                        .backend(GGenBackend.CPU)
                        .engine("fake")
                        .host("localhost")));
    assertTrue(e.stderr().contains("localhost"), e.stderr());
  }

  @Test
  void aServerWhoseFirstLineIsNotTheListeningEventIsProcessExited() throws Exception {
    Assumptions.assumeFalse(Binaries.isWindows(), "a shell script binary");
    Path dir = scriptBinary("echo null\nexec sleep 60\n");
    expectCode(
        GGenErrorCode.PROCESS_EXITED,
        () -> GGen.serve(new GGenServeOptions().binaryDir(dir).backend(GGenBackend.CPU)));
  }

  @Test
  void aServerThatExitsOnItsOwnFailsExited() throws Exception {
    GGenServer server =
        GGen.serve(
            new GGenServeOptions()
                .binaryDir(Support.testBinaryDir(temp.resolve("bin")))
                .modelDir(Files.createDirectories(temp.resolve("models")))
                .backend(GGenBackend.CPU)
                .engine("fake"));
    ProcessHandle.of(server.pid()).orElseThrow().destroyForcibly();
    expectCode(GGenErrorCode.PROCESS_EXITED, failure(server.exited()));
  }

  @Test
  void anIdleSessionDoesNotKeepTheCallersProcessAlive() throws Exception {
    String classpath = System.getenv("GGEN_TEST_CLASSPATH");
    Assumptions.assumeTrue(classpath != null, "GGEN_TEST_CLASSPATH is not set");
    Path bin = Support.testBinaryDir(temp.resolve("bin"));
    Path models = Files.createDirectories(temp.resolve("models"));
    Path source = temp.resolve("Idle.java");
    Files.writeString(
        source,
        """
        import io.github.shiwano.ggen.*;
        import java.nio.file.Path;

        public class Idle {
          public static void main(String[] args) throws Exception {
            GGen.open(new GGenOptions().binaryDir(Path.of(args[0])).modelDir(Path.of(args[1]))
                .backend(GGenBackend.CPU).engine("fake"));
            System.out.println("opened");
          }
        }
        """);
    String java = Path.of(System.getProperty("java.home"), "bin", "java").toString();
    Process process =
        new ProcessBuilder(
                java, "-cp", classpath, source.toString(), bin.toString(), models.toString())
            .redirectErrorStream(true)
            .start();
    try {
      assertTrue(
          process.waitFor(Duration.ofSeconds(60).toSeconds(), TimeUnit.SECONDS),
          "the JVM still runs");
      String output = new String(process.getInputStream().readAllBytes());
      assertEquals(0, process.exitValue(), output);
      assertTrue(output.contains("opened"), output);
    } finally {
      process.destroyForcibly();
    }
  }

  @Test
  void aServerKeepsTheCallersProcessAlive() throws Exception {
    String classpath = System.getenv("GGEN_TEST_CLASSPATH");
    Assumptions.assumeTrue(classpath != null, "GGEN_TEST_CLASSPATH is not set");
    Path bin = Support.testBinaryDir(temp.resolve("bin"));
    Path models = Files.createDirectories(temp.resolve("models"));
    Path source = temp.resolve("Serve.java");
    Files.writeString(
        source,
        """
        import io.github.shiwano.ggen.*;
        import java.nio.file.Path;

        public class Serve {
          public static void main(String[] args) throws Exception {
            GGen.serve(new GGenServeOptions().binaryDir(Path.of(args[0])).modelDir(Path.of(args[1]))
                .backend(GGenBackend.CPU).engine("fake"));
            System.out.println("served");
          }
        }
        """);
    String java = Path.of(System.getProperty("java.home"), "bin", "java").toString();
    Process process =
        new ProcessBuilder(
                java, "-cp", classpath, source.toString(), bin.toString(), models.toString())
            .redirectError(ProcessBuilder.Redirect.DISCARD)
            .start();
    try {
      var reader =
          new java.io.BufferedReader(new java.io.InputStreamReader(process.getInputStream()));
      assertEquals("served", reader.readLine());
      assertFalse(process.waitFor(3, TimeUnit.SECONDS), "the JVM exited");
    } finally {
      process.destroyForcibly();
    }
  }

  @Test
  void anInterruptStopsAWaitForAStuckBinary() throws Exception {
    Assumptions.assumeFalse(Binaries.isWindows());
    Path stuck = temp.resolve("stuck");
    Files.writeString(stuck, "#!/bin/sh\nexec sleep 60\n");
    Files.setPosixFilePermissions(stuck, PosixFilePermissions.fromString("rwx------"));
    AtomicReference<Throwable> error = new AtomicReference<>();
    Thread caller =
        Thread.ofPlatform()
            .start(() -> {
              try {
                Binaries.run(stuck, List.of("--version"));
              } catch (Throwable t) {
                error.set(t);
              }
            });
    Thread.sleep(300);
    caller.interrupt();
    caller.join(Duration.ofSeconds(5));
    assertFalse(caller.isAlive(), "run still waits");
    assertInstanceOf(InterruptedException.class, error.get());
  }

  @Test
  void aSubmittedJobKeepsTheCallersProcessAliveUntilItEnds() throws Exception {
    String classpath = System.getenv("GGEN_TEST_CLASSPATH");
    Assumptions.assumeTrue(classpath != null, "GGEN_TEST_CLASSPATH is not set");
    Path bin = Support.testBinaryDir(temp.resolve("bin"));
    Path models = Files.createDirectories(temp.resolve("models"));
    Path source = temp.resolve("Submit.java");
    Files.writeString(
        source,
        """
        import io.github.shiwano.ggen.*;
        import java.nio.file.Path;

        public class Submit {
          public static void main(String[] args) throws Exception {
            GGen g = GGen.open(new GGenOptions().binaryDir(Path.of(args[0]))
                .modelDir(Path.of(args[1])).backend(GGenBackend.CPU).engine("fake"));
            g.submit(new Krea2ImageGenerate().inputs(new Krea2ImageGenerate.Inputs()
                    .prompt("A teapot.").width(256).height(256)))
                .whenComplete((r, e) -> System.out.println(e == null ? "done" : e));
          }
        }
        """);
    String java = Path.of(System.getProperty("java.home"), "bin", "java").toString();
    Process process =
        new ProcessBuilder(
                java, "-cp", classpath, source.toString(), bin.toString(), models.toString())
            .redirectErrorStream(true)
            .start();
    try {
      assertTrue(process.waitFor(60, TimeUnit.SECONDS), "the JVM still runs");
      String output = new String(process.getInputStream().readAllBytes());
      assertEquals(0, process.exitValue(), output);
      assertTrue(output.contains("done"), output);
    } finally {
      process.destroyForcibly();
    }
  }
}
