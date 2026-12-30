package io.github.shiwano.ggen;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.fasterxml.jackson.core.type.TypeReference;
import com.fasterxml.jackson.databind.JsonNode;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.CancellationException;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.TimeUnit;
import java.util.regex.Pattern;
import java.util.stream.Stream;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.DynamicTest;
import org.junit.jupiter.api.TestFactory;
import org.junit.jupiter.api.io.TempDir;

class SessionsTest {
  @TempDir static Path temp;
  private static Path bin;

  @BeforeAll
  static void link() throws IOException {
    bin = Support.testBinaryDir(Files.createDirectories(temp.resolve("bin")));
  }

  @TestFactory
  Stream<DynamicTest> cases() throws Exception {
    JsonNode file =
        Json.MAPPER.readTree(Support.ROOT.resolve("tests/conformance/sessions.json").toFile());
    List<DynamicTest> tests = new ArrayList<>();
    for (JsonNode c : file.get("cases")) {
      tests.add(
          DynamicTest.dynamicTest(
              c.get("name").asText(),
              () -> {
                try (Case running = new Case(Files.createTempDirectory(temp, "case"))) {
                  for (JsonNode step : c.get("steps")) {
                    running.check(step);
                  }
                }
              }));
    }
    return tests.stream();
  }

  /** The state of one case. */
  private static final class Case implements AutoCloseable {
    final Path dir;
    final List<GGen> sessions = new ArrayList<>();
    final List<GGenServer> servers = new ArrayList<>();
    GGenJob<GGenResult> started;

    Case(Path dir) {
      this.dir = dir;
    }

    void check(JsonNode raw) throws Exception {
      String text = raw.toString().replace("{dir}", dir.toString().replace('\\', '/'));
      if (!servers.isEmpty()) {
        text = text.replace("{url}", servers.getLast().url());
      }
      JsonNode step = Json.MAPPER.readTree(text);
      JsonNode expect = step.path("expect");
      if (expect.has("error") || expect.has("cancelled")) {
        JsonNode want = expect.path("error");
        GGenException e =
            Support.expectCode(
                GGenErrorCode.valueOf(want.path("code").asText("CANCELLED")), () -> act(step));
        if (want.has("field")) {
          assertEquals(want.get("field").asText(), e.field());
        }
        if (want.has("stderr")) {
          assertFinds(want.get("stderr").asText(), e.stderr());
        }
        return;
      }
      Object value = act(step);
      if (expect.has("url")) {
        assertFinds(expect.get("url").asText(), ((GGenServer) value).url());
      }
      if (expect.has("outputs")) {
        Conformance.checkOutputs((GGenResult) value, expect.get("outputs"));
      }
      if (expect.path("expires").asBoolean()) {
        long deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(30);
        for (GGenOutput output : ((GGenResult) value).outputs().values()) {
          for (GGenFile file : Conformance.files(output)) {
            Path path = file.path();
            while (Files.exists(path)) {
              assertTrue(System.nanoTime() < deadline, path + " outlived outputTtl");
              Thread.sleep(50);
            }
          }
        }
      }
    }

    private static void assertFinds(String pattern, String text) {
      assertTrue(
          Pattern.compile(pattern).matcher(text).find(), text + " does not match " + pattern);
    }

    private Object act(JsonNode step) throws Exception {
      for (var write : step.path("write").properties()) {
        Path target = dir.resolve(write.getKey());
        Files.createDirectories(target.getParent());
        Files.writeString(target, write.getValue().asText());
      }
      if (step.has("serve")) {
        JsonNode s = step.get("serve");
        GGenServeOptions options = local(new GGenServeOptions(), s);
        if (s.has("host")) {
          options.host(s.get("host").asText());
        }
        if (s.has("apiKey")) {
          options.apiKey(s.get("apiKey").asText());
        }
        servers.add(GGen.serve(options));
        return servers.getLast();
      }
      if (step.has("open")) {
        sessions.add(GGen.open(openOptions(step.get("open"))));
      }
      if (step.has("run")) {
        JsonNode job = step.get("run");
        return sessions.getLast().run(request(job), jobOptions(job));
      }
      if (step.has("start")) {
        JsonNode job = step.get("start");
        CompletableFuture<Void> running = new CompletableFuture<>();
        started =
            sessions
                .getLast()
                .submit(
                    request(job),
                    jobOptions(job)
                        .onProgress(p -> {
                          if (p.fraction() != null) {
                            running.complete(null);
                          }
                        }));
        started.whenComplete(
            (r, e) -> running.completeExceptionally(new AssertionError("the job ended", e)));
        running.get(30, TimeUnit.SECONDS);
      }
      if (step.has("cancel")) {
        started.cancel(true);
        assertInstanceOf(CancellationException.class, Support.failure(started));
      }
      if (step.has("kill")) {
        boolean server = step.get("kill").asText().equals("server");
        ProcessHandle process =
            ProcessHandle.of(server ? servers.getLast().pid() : sessions.getLast().pid())
                .orElseThrow();
        process.destroyForcibly();
        process.onExit().get(30, TimeUnit.SECONDS);
      }
      if (step.has("close")) {
        sessions.removeLast().close();
      }
      if (step.has("closeServer")) {
        servers.getLast().close();
      }
      if (step.has("waitServer")) {
        try {
          servers.getLast().exited().get();
        } catch (ExecutionException e) {
          throw GGen.rethrow(e.getCause());
        }
      }
      return null;
    }

    private GGenOptions openOptions(JsonNode o) {
      GGenOptions options = new GGenOptions();
      if (o.has("url")) {
        options.binaryDir(bin).url(o.get("url").asText());
        modelDirs(options, o);
      } else {
        local(options, o);
      }
      if (o.has("device")) {
        options.device(o.get("device").asInt());
      }
      if (o.has("outputTtl")) {
        options.outputTtl(o.get("outputTtl").asInt());
      }
      if (o.has("apiKey")) {
        options.apiKey(o.get("apiKey").asText());
      }
      return options;
    }

    private <T extends LocalOptions<T>> T local(T options, JsonNode step) {
      if (!step.has("modelDir")) {
        options.modelDir(dir.resolve("models"));
      }
      modelDirs(options, step);
      return options.binaryDir(bin).backend(GGenBackend.CPU).engine("fake");
    }

    private static void modelDirs(LocalOptions<?> options, JsonNode step) {
      for (JsonNode modelDir : step.path("modelDir")) {
        options.modelDir(Path.of(modelDir.asText()));
      }
    }

    private static GGenRawRequest request(JsonNode job) {
      Map<String, Object> inputs = map(job.get("inputs"));
      inputs.replaceAll((name, value) ->
          value instanceof Map<?, ?> m && m.get("$repeat") instanceof Integer n
              ? "a".repeat(n)
              : value);
      GGenRawRequest request = new GGenRawRequest(job.get("kind").asText()).inputs(inputs);
      return job.has("components") ? request.components(map(job.get("components"))) : request;
    }

    private static Map<String, Object> map(JsonNode node) {
      return Json.MAPPER.convertValue(node, new TypeReference<Map<String, Object>>() {});
    }

    private static GGenJobOptions jobOptions(JsonNode job) {
      return new GGenJobOptions().id(job.path("id").asText(null));
    }

    @Override
    public void close() {
      for (GGen session : sessions.reversed()) {
        session.close();
      }
      for (GGenServer server : servers.reversed()) {
        server.close();
      }
    }
  }
}
