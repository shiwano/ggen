package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.node.ObjectNode;
import java.util.Map;

/**
 * Downloads the components a kind loads, the defaults with any of {@code components} in their
 * place, without generating.
 */
public final class GGenFetchRequest extends GGenRequest<Void> {
  private final String kind;
  private Map<String, GGenComponentWithLoras> components;

  /** Fetches the default components of {@code kind}, such as {@code krea2/image.generate}. */
  public GGenFetchRequest(String kind) {
    this.kind = kind;
  }

  /** The kind. */
  public String kind() {
    return kind;
  }

  /** The components that replace the defaults, or null. */
  public Map<String, GGenComponentWithLoras> components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public GGenFetchRequest components(Map<String, GGenComponentWithLoras> components) {
    this.components = components;
    return this;
  }

  @Override
  ObjectNode encode() {
    ObjectNode model = Json.MAPPER.createObjectNode().put("kind", kind);
    if (components != null) {
      model.set("components", Json.MAPPER.valueToTree(components));
    }
    ObjectNode request = Json.MAPPER.createObjectNode().put("kind", "fetch");
    request.set("model", model);
    return request;
  }

  @Override
  Void decode(GGenResult result) {
    return null;
  }
}
