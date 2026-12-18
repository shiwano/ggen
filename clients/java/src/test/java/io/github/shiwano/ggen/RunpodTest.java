package io.github.shiwano.ggen;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.junit.jupiter.api.Assertions.fail;

import com.fasterxml.jackson.core.type.TypeReference;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.function.Function;
import java.util.regex.Pattern;
import java.util.stream.Stream;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.DynamicTest;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.TestFactory;
import org.junit.jupiter.api.io.TempDir;

class RunpodTest {
  private static final String KEY = "conformance-key";
  private static final Path FAKE_PROVIDER =
      Support.ROOT
          .resolve("target/debug")
          .resolve(Binaries.isWindows() ? "ggen-fake-provider.exe" : "ggen-fake-provider");
  private static final HttpClient HTTP = HttpClient.newHttpClient();

  @TempDir static Path temp;
  private static Path bin;

  @BeforeAll
  static void link() throws IOException {
    bin = Support.testBinaryDir(Files.createDirectories(temp.resolve("bin")));
  }

  /** A {@code ggen-fake-provider runpod} for {@code ggen} until close. */
  static final class FakeRunpod implements AutoCloseable {
    final Process process;
    final Map<String, String> env;
    final String control;

    FakeRunpod() throws IOException {
      process =
          new ProcessBuilder(
                  FAKE_PROVIDER.toString(),
                  "runpod",
                  "--ggen",
                  Support.BINARY.toString(),
                  "--api-key",
                  KEY,
                  "--lease-ttl",
                  "1")
              .redirectError(ProcessBuilder.Redirect.INHERIT)
              .start();
      BufferedReader reader =
          new BufferedReader(
              new InputStreamReader(process.getInputStream(), StandardCharsets.UTF_8));
      JsonNode started = Json.MAPPER.readTree(reader.readLine());
      env = Json.MAPPER.convertValue(started.get("env"), new TypeReference<>() {});
      control = started.get("control").asText();
    }

    /** The options of the binary under test pointed at this fake. */
    GGenOptions options() {
      GGenOptions options = new GGenOptions().binaryDir(bin).env("RUNPOD_API_KEY", KEY);
      env.forEach(options::env);
      return options;
    }

    JsonNode call(String method, String path, JsonNode body) throws Exception {
      HttpRequest.BodyPublisher publisher =
          body == null
              ? HttpRequest.BodyPublishers.noBody()
              : HttpRequest.BodyPublishers.ofByteArray(Json.bytes(body));
      HttpResponse<String> response =
          HTTP.send(
              HttpRequest.newBuilder(URI.create(control + "/" + path))
                  .method(method, publisher)
                  .build(),
              HttpResponse.BodyHandlers.ofString());
      assertEquals(200, response.statusCode(), response.body());
      return Json.MAPPER.readTree(response.body());
    }

    JsonNode pods() throws Exception {
      return call("GET", "instances", null);
    }

    @Override
    public void close() throws IOException {
      process.getOutputStream().close();
      process.onExit().completeOnTimeout(process, 30, TimeUnit.SECONDS).join();
      if (process.isAlive()) {
        process.destroyForcibly().onExit().join();
      }
    }
  }

  @TestFactory
  Stream<DynamicTest> cases() throws Exception {
    JsonNode file =
        Json.MAPPER.readTree(Support.ROOT.resolve("tests/conformance/runpod.json").toFile());
    List<DynamicTest> tests = new ArrayList<>();
    for (JsonNode c : file.get("cases")) {
      tests.add(DynamicTest.dynamicTest(c.get("name").asText(), () -> run(c)));
    }
    return tests.stream();
  }

  private static void run(JsonNode c) throws Exception {
    List<GGen> sessions = new ArrayList<>();
    try (FakeRunpod fake = new FakeRunpod()) {
      try {
        int i = 0;
        for (JsonNode s : c.get("steps")) {
          String at = "step " + i++;
          JsonNode expect = s.path("expect");
          ObjectNode result;
          try {
            result = step(s, sessions, fake);
            if (expect.has("error")) {
              fail(at + ": expected a failure");
            }
          } catch (GGenException e) {
            if (!expect.has("error")) {
              throw e;
            }
            JsonNode want = expect.get("error");
            assertEquals(GGenErrorCode.valueOf(want.get("code").asText()), e.code(), at);
            if (want.has("message")) {
              assertTrue(
                  Pattern.compile(want.get("message").asText()).matcher(e.getMessage()).find(),
                  at + ": " + e.getMessage());
            }
            result = Json.MAPPER.createObjectNode();
          }
          if (expect.has("provision")) {
            assertEquals(expect.get("provision"), result.get("provision"), at);
          }
          if (expect.has("outputs")) {
            Conformance.contains(at + ".outputs", result.get("outputs"), expect.get("outputs"));
          }
          for (String key : List.of("instances", "stopped")) {
            if (expect.has(key)) {
              containsAll(at + "." + key, result.get(key), expect.get(key));
            }
          }
          if (expect.has("created")) {
            containsAll(at + ".created", fake.call("GET", "created", null), expect.get("created"));
          }
          if (expect.has("pods")) {
            containsAll(at + ".pods", fake.pods(), expect.get("pods"));
          }
        }
      } finally {
        for (GGen ggen : sessions.reversed()) {
          ggen.close();
        }
      }
    }
  }

  private static void containsAll(String path, JsonNode actual, JsonNode expected) {
    assertTrue(actual != null && actual.isArray(), path + ": not an array: " + actual);
    assertEquals(expected.size(), actual.size(), path + ": " + actual);
    for (int i = 0; i < expected.size(); i++) {
      Conformance.contains(path + "[" + i + "]", actual.get(i), expected.get(i));
    }
  }

  @SuppressWarnings("unchecked")
  private static ObjectNode step(JsonNode s, List<GGen> sessions, FakeRunpod fake)
      throws Exception {
    ObjectNode result = Json.MAPPER.createObjectNode();
    if (s.has("fake")) {
      fake.call("PATCH", "state", s.get("fake"));
    } else if (s.has("open")) {
      JsonNode o = s.get("open");
      GGenRunpodOptions runpod = new GGenRunpodOptions();
      JsonNode gpu = o.get("gpu");
      if (gpu.isArray()) {
        List<String> ids = new ArrayList<>();
        gpu.forEach(id -> ids.add(id.asText()));
        runpod.gpu(ids);
      } else {
        runpod.gpu(gpu.asText());
      }
      if (o.has("name")) {
        runpod.name(o.get("name").asText());
      }
      if (o.has("containerDisk")) {
        runpod.containerDisk(o.get("containerDisk").asInt());
      }
      if (o.has("unusedTimeout")) {
        runpod.unusedTimeout(o.get("unusedTimeout").asInt());
      }
      if (o.has("apiKey")) {
        runpod.apiKey(o.get("apiKey").asText());
      }
      List<String> provision = Collections.synchronizedList(new ArrayList<>());
      GGenOptions options =
          fake.options()
              .runpod(runpod)
              .onProvision(p -> {
                if (provision.isEmpty() || !provision.getLast().equals(p.status())) {
                  provision.add(p.status());
                }
              });
      if (o.has("hfToken")) {
        options.hfToken(o.get("hfToken").asText());
      }
      if (o.has("civitaiToken")) {
        options.civitaiToken(o.get("civitaiToken").asText());
      }
      if (o.has("ggenApiKey")) {
        options.apiKey(o.get("ggenApiKey").asText());
      }
      sessions.add(GGen.open(options));
      result.set("provision", Json.MAPPER.valueToTree(provision));
    } else if (s.has("connect")) {
      JsonNode c = s.get("connect");
      String name = c.get("name").asText();
      GGenInstance instance =
          GGen.instances(fake.options()).stream()
              .filter(i -> i.name().equals(name))
              .findFirst()
              .orElseThrow(() -> new AssertionError("no instance named " + name));
      GGenOptions options = new GGenOptions().binaryDir(bin).url(instance.url());
      if (c.has("ggenApiKey")) {
        options.apiKey(c.get("ggenApiKey").asText());
      }
      sessions.add(GGen.open(options));
    } else if (s.has("generate")) {
      JsonNode g = s.get("generate");
      GGenResult r =
          sessions
              .getLast()
              .generate(
                  new GGenRawRequest(g.get("kind").asText())
                      .inputs(Json.MAPPER.convertValue(g.get("inputs"), Map.class)));
      ObjectNode outputs = result.putObject("outputs");
      r.outputs().forEach((name, output) -> outputs.set(name, Conformance.view(output)));
    } else if (s.has("close")) {
      sessions.removeLast().close();
    } else if (s.has("instances")) {
      GGenOptions options = withApiKey(fake.options(), s.get("instances"));
      result.set("instances", Json.MAPPER.valueToTree(GGen.instances(options)));
    } else if (s.has("stop")) {
      JsonNode stop = s.get("stop");
      List<String> names = null;
      if (stop.has("names")) {
        names = new ArrayList<>();
        for (JsonNode name : stop.get("names")) {
          names.add(name.asText());
        }
      }
      GGenOptions options = withApiKey(fake.options(), stop);
      result.set(
          "stopped",
          Json.MAPPER.valueToTree(
              GGen.stopInstances(names, stop.path("force").asBoolean(), options)));
    } else {
      fail("no action in " + s);
    }
    return result;
  }

  private static GGenOptions withApiKey(GGenOptions options, JsonNode step) {
    return step.has("apiKey")
        ? options.runpod(new GGenRunpodOptions().apiKey(step.get("apiKey").asText()))
        : options;
  }

  @Test
  void thePodOfASessionThatExitsUnexpectedlyStopsOnceItsLeaseExpires() throws Exception {
    try (FakeRunpod fake = new FakeRunpod()) {
      fake.call("PATCH", "state", Json.MAPPER.readTree("{\"placeable\": [\"A\"]}"));
      GGen ggen = GGen.open(fake.options().runpod(new GGenRunpodOptions().gpu("A").name("crash")));
      ProcessHandle.of(ggen.pid()).orElseThrow().destroyForcibly();
      ggen.close();
      assertEquals(1, fake.pods().size());
      Thread.sleep(1500);
      List<GGenInstance> stopped = GGen.stopInstances(List.of("crash"), false, fake.options());
      assertEquals("crash", stopped.getFirst().name());
      assertEquals(0, fake.pods().size());
    }
  }

  @Test
  void aThrowingOnProvisionFailsOpenAndThePodIsStopped() throws Exception {
    try (FakeRunpod fake = new FakeRunpod()) {
      fake.call("PATCH", "state", Json.MAPPER.readTree("{\"placeable\": [\"A\"]}"));
      IllegalStateException thrown = new IllegalStateException("from onProvision");
      IllegalStateException e =
          assertThrows(
              IllegalStateException.class,
              () ->
                  GGen.open(
                      fake.options()
                          .runpod(new GGenRunpodOptions().gpu("A"))
                          .onProvision(p -> {
                            throw thrown;
                          })));
      assertSame(thrown, e);
      for (int i = 0; i < 100 && fake.pods().size() > 0; i++) {
        Thread.sleep(100);
      }
      assertEquals(0, fake.pods().size());
    }
  }

  @Test
  void anInterruptedOpenStopsThePod() throws Exception {
    try (FakeRunpod fake = new FakeRunpod()) {
      fake.call(
          "PATCH",
          "state",
          Json.MAPPER.readTree("{\"placeable\": [\"A\"], \"startingReads\": 100000}"));
      CountDownLatch starting = new CountDownLatch(1);
      CompletableFuture<Throwable> failure = new CompletableFuture<>();
      Thread opening =
          Thread.ofPlatform()
              .start(() -> {
                try {
                  GGen.open(
                          fake.options()
                              .runpod(new GGenRunpodOptions().gpu("A"))
                              .onProvision(p -> {
                                if (!p.status().equals("creating")) {
                                  starting.countDown();
                                }
                              }))
                      .close();
                  failure.complete(null);
                } catch (Throwable t) {
                  failure.complete(t);
                }
              });
      assertTrue(starting.await(30, TimeUnit.SECONDS), "no starting provision");
      assertEquals(1, fake.pods().size());
      opening.interrupt();
      assertInstanceOf(InterruptedException.class, failure.get(30, TimeUnit.SECONDS));
      assertEquals(0, fake.pods().size());
    }
  }

  @Test
  void optionsOfAnotherModeOrOutOfRangeAreRefusedOnTheirField() throws Exception {
    Function<GGenRunpodOptions, GGenOptions> runpod =
        r -> new GGenOptions().binaryDir(bin).runpod(r);
    Map<String, GGenOptions> invalid =
        Map.of(
            "modelDir", runpod.apply(new GGenRunpodOptions().gpu("A")).modelDir(temp),
            "url", runpod.apply(new GGenRunpodOptions().gpu("A")).url("http://x"),
            "runpod.name", runpod.apply(new GGenRunpodOptions().gpu("A").name("Bad")),
            "runpod.gpu", runpod.apply(new GGenRunpodOptions().gpu()),
            "runpod.containerDisk", runpod.apply(new GGenRunpodOptions().gpu("A").containerDisk(0)),
            "runpod.unusedTimeout",
                runpod.apply(new GGenRunpodOptions().gpu("A").unusedTimeout(59)),
            "onProvision", new GGenOptions().binaryDir(bin).onProvision(p -> {}));
    for (Map.Entry<String, GGenOptions> c : invalid.entrySet()) {
      GGenException e =
          Support.expectCode(GGenErrorCode.INPUT_INVALID, () -> GGen.open(c.getValue()));
      assertEquals(c.getKey(), e.field(), e.getMessage());
    }
    GGenException e =
        Support.expectCode(
            GGenErrorCode.INPUT_INVALID,
            () -> GGen.stopInstances(List.of("Bad"), false, new GGenOptions().binaryDir(bin)));
    assertEquals("names", e.field());
  }
}
