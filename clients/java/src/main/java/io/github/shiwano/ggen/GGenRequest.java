package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import java.nio.file.InvalidPathException;
import java.nio.file.Path;
import java.util.List;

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

  /** Makes each {@code path} in the media inputs absolute against the current directory. */
  static ObjectNode absolutePaths(ObjectNode request) {
    JsonNode inputs = request.path("inputs");
    for (String key : Kinds.MEDIA_INPUTS.getOrDefault(request.path("kind").asText(), List.of())) {
      absolutePath(inputs.get(key));
    }
    return request;
  }

  private static void absolutePath(JsonNode value) {
    if (value == null) {
      return;
    }
    if (value instanceof ObjectNode object) {
      JsonNode path = object.get("path");
      if (path != null && path.isTextual() && !path.asText().isEmpty()) {
        try {
          object.put("path", Path.of(path.asText()).toAbsolutePath().normalize().toString());
        } catch (InvalidPathException e) {
          // The session rejects it with its field.
        }
      }
    }
    value.forEach(GGenRequest::absolutePath);
  }

  static ObjectNode withKind(String kind, JsonNode body) {
    ObjectNode request = Json.MAPPER.createObjectNode().put("kind", kind);
    if (body instanceof ObjectNode object) {
      request.setAll(object);
    }
    return request;
  }
}
