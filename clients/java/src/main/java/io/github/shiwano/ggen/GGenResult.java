package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.node.ObjectNode;
import java.util.Collections;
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
}
