package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.Map;

/** The outputs of a job by name, and the request as run. */
public final class GGenResult {
  private final Map<String, GGenOutput> outputs;
  private final ObjectNode request;

  GGenResult(Map<String, GGenOutput> outputs, ObjectNode request) {
    this.outputs = Collections.unmodifiableMap(outputs);
    this.request = request;
  }

  /** The outputs by name. */
  public Map<String, GGenOutput> outputs() {
    return outputs;
  }

  /** The output of {@code name}, or null. */
  public GGenOutput get(String name) {
    return outputs.get(name);
  }

  /** The request as run, with defaults and the seed filled in. */
  public ObjectNode request() {
    return request;
  }

  <T extends GGenOutput> T take(Class<T> type, String name) {
    GGenOutput output = outputs.get(name);
    return type.isInstance(output) ? type.cast(output) : null;
  }

  /** The result that a succeeded event of the session holds. */
  static GGenResult of(JsonNode event, Moves moves) {
    Map<String, GGenOutput> outputs = new LinkedHashMap<>();
    JsonNode list = event.get("outputs");
    if (list != null && list.isArray()) {
      for (JsonNode o : list) {
        GGenOutput output = output(o, moves);
        outputs.put(output.name(), output);
      }
    }
    JsonNode request = event.get("request");
    return new GGenResult(
        outputs, request instanceof ObjectNode object ? object : Json.MAPPER.createObjectNode());
  }

  private static GGenOutput output(JsonNode o, Moves moves) {
    String name = Json.text(o, "name");
    String type = Json.text(o, "type");
    if (type == null) {
      throw new GGenException(GGenErrorCode.INTERNAL, "output " + name + " has no type");
    }
    GGenOutput output = Outputs.decode(type, o, moves);
    if (output == null) {
      throw new GGenException(
          GGenErrorCode.INTERNAL, "output " + name + " of unknown type " + type);
    }
    return output;
  }
}
