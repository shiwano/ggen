package io.github.shiwano.ggen;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.junit.jupiter.api.Assertions.fail;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import java.io.IOException;
import java.math.BigDecimal;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.HexFormat;
import java.util.List;
import java.util.Map;
import java.util.TreeSet;

/** Matching of the expectations of the conformance cases. */
final class Conformance {
  private Conformance() {}

  /** Checks that {@code actual} holds the expected values; {"$type": "integer"} matches any. */
  static void contains(String path, JsonNode actual, JsonNode expected) {
    String mismatch = mismatch(path, actual, expected);
    if (mismatch != null) {
      fail(mismatch);
    }
  }

  static boolean matches(JsonNode actual, JsonNode expected) {
    return mismatch("", actual, expected) == null;
  }

  private static String mismatch(String path, JsonNode actual, JsonNode expected) {
    if (expected.isObject()) {
      if ("integer".equals(expected.path("$type").asText(null))) {
        return actual != null && actual.isNumber() && isIntegral(actual.decimalValue())
            ? null
            : path + ": want an integer, got " + actual;
      }
      if ("number".equals(expected.path("$type").asText(null))) {
        return actual != null && actual.isNumber() ? null : path + ": want a number, got " + actual;
      }
      JsonNode suffix = expected.get("$suffix");
      if (suffix != null && suffix.isArray()) {
        if (actual == null || !actual.isArray() || actual.size() < suffix.size()) {
          return path + ": want an array ending with " + suffix + ", got " + actual;
        }
        for (int i = 0; i < suffix.size(); i++) {
          if (!same(actual.get(actual.size() - suffix.size() + i), suffix.get(i))) {
            return path + ": want an array ending with " + suffix + ", got " + actual;
          }
        }
        return null;
      }
      if (actual == null || !actual.isObject()) {
        return path + ": want an object, got " + actual;
      }
      for (Map.Entry<String, JsonNode> field : expected.properties()) {
        String m =
            mismatch(path + "." + field.getKey(), actual.get(field.getKey()), field.getValue());
        if (m != null) {
          return m;
        }
      }
      return null;
    }
    return same(actual, expected) ? null : path + ": want " + expected + ", got " + actual;
  }

  private static boolean same(JsonNode actual, JsonNode expected) {
    return actual != null && expected.equals(Conformance::compare, actual);
  }

  private static int compare(JsonNode a, JsonNode b) {
    if (a.isNumber() && b.isNumber()) {
      return a.decimalValue().compareTo(b.decimalValue());
    }
    return a.equals(b) ? 0 : 1;
  }

  private static boolean isIntegral(BigDecimal value) {
    return value.stripTrailingZeros().scale() <= 0;
  }

  static ObjectNode view(GGenOutput output) {
    ObjectNode view = Json.MAPPER.createObjectNode().put("mediaType", output.mediaType());
    switch (output) {
      case GGenImage o ->
          view.put("type", "image").put("width", o.width()).put("height", o.height());
      case GGenAudio o ->
          view.put("type", "audio").put("sampleRate", o.sampleRate()).put("channels", o.channels());
      case GGenVideo o -> {
        view.put("type", "video")
            .put("width", o.width())
            .put("height", o.height())
            .put("fps", o.fps())
            .put("count", o.count());
        view.set("audio", Json.MAPPER.valueToTree(o.audio()));
      }
      case GGenTranscript o -> view.put("type", "transcript");
      case GGenBeats o -> view.put("type", "beats");
      case GGenRaster o ->
          view.put("type", "raster")
              .put("width", o.width())
              .put("height", o.height())
              .put("channels", o.channels())
              .put("dtype", o.dtype())
              .put("byteOrder", o.byteOrder())
              .put("layout", o.layout())
              .put("count", o.count())
              .put("fps", o.fps());
      case GGenIntrinsics o -> view.put("type", "intrinsics");
      case GGenEmbedding o -> view.put("type", "embedding");
      case GGenDetections o -> view.put("type", "detections");
      case GGenShots o -> view.put("type", "shots");
      case GGenTracks o -> view.put("type", "tracks");
      case GGenPoses o -> view.put("type", "poses");
      case GGenFaces o -> view.put("type", "faces");
      case GGenCaption o -> view.put("type", "caption");
      case GGenClasses o -> view.put("type", "classes");
      case GGenTrajectories o -> view.put("type", "trajectories");
      case GGenCameras o -> view.put("type", "cameras");
      case GGenImages o ->
          view.put("type", "images")
              .put("count", o.count())
              .put("width", o.width())
              .put("height", o.height())
              .put("fps", o.fps());
    }
    return view;
  }

  /** Checks that {@code result} holds exactly the outputs {@code expected}, each file whole. */
  static void checkOutputs(GGenResult result, JsonNode expected) throws IOException {
    TreeSet<String> want = new TreeSet<>();
    expected.fieldNames().forEachRemaining(want::add);
    assertEquals(want, new TreeSet<>(result.outputs().keySet()));
    for (String name : want) {
      GGenOutput output = result.get(name);
      contains(name, view(output), expected.get(name));
      checkFiles(output);
    }
  }

  static void checkFile(GGenFile file) throws IOException {
    byte[] data = file.bytes();
    assertEquals(file.size(), data.length, file.name() + ": size");
    MessageDigest digest;
    try {
      digest = MessageDigest.getInstance("SHA-256");
    } catch (NoSuchAlgorithmException e) {
      throw new IllegalStateException(e);
    }
    assertEquals(file.sha256(), HexFormat.of().formatHex(digest.digest(data)), file.name());
  }

  static void checkFiles(GGenOutput output) throws IOException {
    List<? extends GGenFile> files = files(output);
    assertTrue(!files.isEmpty(), output.name() + ": no items");
    for (GGenFile file : files) {
      checkFile(file);
    }
  }

  static List<? extends GGenFile> files(GGenOutput output) {
    return switch (output) {
      case GGenFile file -> List.of(file);
      case GGenImages images -> images.items();
    };
  }
}
