package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.ObjectNode;

/**
 * A job request whose result is {@code R}: a generated kind such as {@code Krea2ImageGenerate},
 * {@link GGenRawRequest} or {@link GGenFetchRequest}.
 *
 * @param <R> the result
 */
public abstract class GGenRequest<R> {
  GGenRequest() {}

  abstract ObjectNode encode();

  abstract R decode(GGenResult result);

  static ObjectNode withKind(String kind, JsonNode body) {
    ObjectNode request = Json.MAPPER.createObjectNode().put("kind", kind);
    if (body instanceof ObjectNode object) {
      request.setAll(object);
    }
    return request;
  }
}
