package io.github.shiwano.ggen;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.junit.jupiter.api.Assertions.fail;
import static org.junit.jupiter.api.Assumptions.assumeFalse;

import com.fasterxml.jackson.core.type.TypeReference;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ObjectNode;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.TreeSet;
import java.util.concurrent.CancellationException;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutionException;
import java.util.stream.Stream;
import org.junit.jupiter.api.AfterAll;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.DynamicTest;
import org.junit.jupiter.api.TestFactory;
import org.junit.jupiter.api.io.TempDir;

class ConformanceTest {
  @TempDir static Path temp;
  private static GGen ggen;

  @BeforeAll
  static void open() throws Exception {
    ggen = Support.openFake(temp);
  }

  @AfterAll
  static void close() {
    ggen.close();
  }

  @TestFactory
  Stream<DynamicTest> cases() throws Exception {
    JsonNode file =
        Json.MAPPER.readTree(Support.ROOT.resolve("tests/conformance/cases.json").toFile());
    List<DynamicTest> tests = new ArrayList<>();
    for (JsonNode c : file.get("cases")) {
      tests.add(DynamicTest.dynamicTest(c.get("name").asText(), () -> run(c)));
    }
    return tests.stream();
  }

  private static Object resolveMedia(JsonNode value) {
    if (value.isArray()) {
      List<Object> out = new ArrayList<>();
      value.forEach(item -> out.add(resolveMedia(item)));
      return out;
    }
    if (value.isObject()) {
      if (value.has("$media")) {
        return Support.MEDIA.resolve(value.get("$media").asText()).toString();
      }
      if (value.has("$nested")) {
        Object nested = List.of();
        for (int i = 1; i < value.get("$nested").asInt(); i++) {
          nested = List.of(nested);
        }
        return nested;
      }
      Map<String, Object> out = new LinkedHashMap<>();
      value.properties().forEach(e -> out.put(e.getKey(), resolveMedia(e.getValue())));
      return out;
    }
    return Json.MAPPER.convertValue(value, Object.class);
  }

  private static Map<String, Object> map(JsonNode node) {
    return node == null
        ? null
        : Json.MAPPER.convertValue(node, new TypeReference<Map<String, Object>>() {});
  }

  @SuppressWarnings("unchecked")
  private static void run(JsonNode c) throws Exception {
    assumeFalse(c.has("cwd"), "the JVM cannot change its current directory");
    List<GGenProgress> progress = Collections.synchronizedList(new ArrayList<>());
    List<GGenLogRecord> logged = Collections.synchronizedList(new ArrayList<>());
    CompletableFuture<GGenJob<?>> submitted = new CompletableFuture<>();
    boolean cancel = "onProgress".equals(c.path("cancel").asText(null));
    GGenJobOptions options =
        new GGenJobOptions()
            .onProgress(p -> {
              progress.add(p);
              if (cancel && p.fraction() != null) {
                submitted.join().cancel(true);
              }
            })
            .onLog(logged::add)
            .id(c.path("id").asText(null));
    String fetch = c.path("fetch").asText(null);
    GGenJob<?> job;
    if (fetch != null) {
      Map<String, GGenComponentWithLoras> components =
          c.has("components")
              ? Json.MAPPER.convertValue(
                  c.get("components"), new TypeReference<Map<String, GGenComponentWithLoras>>() {})
              : null;
      job =
          ggen.submit(
              new GGenFetchRequest(fetch)
                  .components(components)
                  .verify(c.path("verify").asBoolean()),
              options);
    } else {
      job =
          ggen.submit(
              new GGenRawRequest(c.get("kind").asText())
                  .inputs((Map<String, Object>) resolveMedia(c.get("inputs")))
                  .params(map(c.get("params")))
                  .formats(map(c.get("formats"))),
              options);
    }
    submitted.complete(job);
    Object result = null;
    Throwable error = null;
    try {
      result = job.get();
    } catch (ExecutionException e) {
      error = e.getCause();
    } catch (CancellationException e) {
      error = e;
    }

    JsonNode expect = c.get("expect");
    if (expect.path("cancelled").asBoolean()) {
      assertInstanceOf(CancellationException.class, error, String.valueOf(error));
      return;
    }
    if (expect.has("error")) {
      JsonNode want = expect.get("error");
      GGenException e = Support.expectCode(GGenErrorCode.valueOf(want.get("code").asText()), error);
      if (want.has("field")) {
        assertEquals(want.get("field").asText(), e.field());
      }
      if (want.has("message")) {
        assertEquals(want.get("message").asText(), e.getMessage());
      }
      if (want.path("log").asBoolean()) {
        assertFalse(e.log().isEmpty(), "log: empty");
        assertEquals(e.log(), logged);
      }
      return;
    }
    if (error != null) {
      fail(error);
    }
    if (fetch != null) {
      return;
    }
    GGenResult r = (GGenResult) result;
    if (expect.has("outputs")) {
      JsonNode outputs = expect.get("outputs");
      TreeSet<String> want = new TreeSet<>();
      outputs.properties().forEach(e -> want.add(e.getKey()));
      assertEquals(want, new TreeSet<>(r.outputs().keySet()));
      for (String name : want) {
        GGenOutput output = r.get(name);
        Conformance.contains(name, Conformance.view(output), outputs.get(name));
        Conformance.checkFiles(output);
      }
    }
    if (expect.has("transcript")) {
      GGenTranscript transcript =
          assertInstanceOf(GGenTranscript.class, r.get("transcript"), "transcript: type");
      Conformance.contains(
          "transcript",
          new ObjectMapper().valueToTree(transcript.read()),
          expect.get("transcript"));
    }
    if (expect.has("beats")) {
      GGenBeats beats = assertInstanceOf(GGenBeats.class, r.get("beats"), "beats: type");
      Conformance.contains(
          "beats", new ObjectMapper().valueToTree(beats.read()), expect.get("beats"));
    }
    if (expect.has("intrinsics")) {
      GGenIntrinsics intrinsics =
          assertInstanceOf(GGenIntrinsics.class, r.get("intrinsics"), "intrinsics: type");
      Conformance.contains(
          "intrinsics",
          new ObjectMapper().valueToTree(intrinsics.read()),
          expect.get("intrinsics"));
    }
    if (expect.has("embedding")) {
      GGenEmbedding embedding =
          assertInstanceOf(GGenEmbedding.class, r.get("embedding"), "embedding: type");
      Conformance.contains(
          "embedding", new ObjectMapper().valueToTree(embedding.read()), expect.get("embedding"));
    }
    if (expect.has("detections")) {
      GGenDetections detections =
          assertInstanceOf(GGenDetections.class, r.get("detections"), "detections: type");
      Conformance.contains(
          "detections",
          new ObjectMapper().valueToTree(detections.read()),
          expect.get("detections"));
    }
    if (expect.has("shots")) {
      GGenShots shots = assertInstanceOf(GGenShots.class, r.get("shots"), "shots: type");
      Conformance.contains(
          "shots", new ObjectMapper().valueToTree(shots.read()), expect.get("shots"));
    }
    if (expect.has("tracks")) {
      GGenTracks tracks = assertInstanceOf(GGenTracks.class, r.get("tracks"), "tracks: type");
      Conformance.contains(
          "tracks", new ObjectMapper().valueToTree(tracks.read()), expect.get("tracks"));
    }
    if (expect.has("poses")) {
      GGenPoses poses = assertInstanceOf(GGenPoses.class, r.get("poses"), "poses: type");
      Conformance.contains(
          "poses", new ObjectMapper().valueToTree(poses.read()), expect.get("poses"));
    }
    if (expect.has("faces")) {
      GGenFaces faces = assertInstanceOf(GGenFaces.class, r.get("faces"), "faces: type");
      Conformance.contains(
          "faces", new ObjectMapper().valueToTree(faces.read()), expect.get("faces"));
    }
    if (expect.has("caption")) {
      GGenCaption caption = assertInstanceOf(GGenCaption.class, r.get("caption"), "caption: type");
      Conformance.contains(
          "caption", new ObjectMapper().valueToTree(caption.read()), expect.get("caption"));
    }
    if (expect.has("classes")) {
      GGenClasses classes = assertInstanceOf(GGenClasses.class, r.get("classes"), "classes: type");
      Conformance.contains(
          "classes", new ObjectMapper().valueToTree(classes.read()), expect.get("classes"));
    }
    if (expect.has("trajectories")) {
      GGenTrajectories trajectories =
          assertInstanceOf(GGenTrajectories.class, r.get("trajectories"), "trajectories: type");
      Conformance.contains(
          "trajectories",
          new ObjectMapper().valueToTree(trajectories.read()),
          expect.get("trajectories"));
    }
    if (expect.has("cameras")) {
      GGenCameras cameras = assertInstanceOf(GGenCameras.class, r.get("cameras"), "cameras: type");
      Conformance.contains(
          "cameras", new ObjectMapper().valueToTree(cameras.read()), expect.get("cameras"));
    }
    if (expect.has("request")) {
      Conformance.contains("request", r.request(), expect.get("request"));
    }
    if (expect.has("progress")) {
      JsonNode want = expect.get("progress");
      boolean matched =
          progress.stream()
              .anyMatch(p -> {
                ObjectNode view =
                    Json.MAPPER
                        .createObjectNode()
                        .put("status", p.status())
                        .put("queuePosition", p.queuePosition())
                        .put("fraction", p.fraction());
                return Conformance.matches(view, want);
              });
      assertTrue(matched, "no progress matches " + want + " in " + progress);
    }
  }
}
