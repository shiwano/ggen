package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * A request of any kind with the keys of the request JSON. A string or {@link Path} in an input
 * that holds files is a file path.
 */
public final class GGenRawRequest extends GGenRequest<GGenResult> {
  private final String kind;
  private Map<String, ?> inputs = Map.of();
  private Map<String, ?> params = Map.of();
  private Map<String, ?> formats;
  private Map<String, ?> components;

  /** A request of {@code kind}, such as {@code krea2/image.generate}. */
  public GGenRawRequest(String kind) {
    this.kind = kind;
  }

  /** The kind. */
  public String kind() {
    return kind;
  }

  /** Sets the inputs. */
  public GGenRawRequest inputs(Map<String, ?> inputs) {
    this.inputs = inputs;
    return this;
  }

  /** Sets the params. */
  public GGenRawRequest params(Map<String, ?> params) {
    this.params = params;
    return this;
  }

  /** Sets the output formats. */
  public GGenRawRequest formats(Map<String, ?> formats) {
    this.formats = formats;
    return this;
  }

  /** Sets the components that replace the defaults. */
  public GGenRawRequest components(Map<String, ?> components) {
    this.components = components;
    return this;
  }

  @Override
  ObjectNode encode() {
    List<String> media = Kinds.MEDIA_INPUTS.getOrDefault(kind, List.of());
    Map<String, Object> resolved = new LinkedHashMap<>();
    if (inputs != null) {
      inputs.forEach(
          (key, value) -> resolved.put(key, media.contains(key) ? mediaRef(value) : value));
    }
    ObjectNode request = Json.MAPPER.createObjectNode().put("kind", kind);
    request.set("inputs", tree(resolved));
    request.set("params", tree(params == null ? Map.of() : params));
    if (formats != null) {
      request.set("formats", tree(formats));
    }
    if (components != null) {
      request.set("components", tree(components));
    }
    return request;
  }

  @Override
  GGenResult decode(GGenResult result) {
    return result;
  }

  private static JsonNode tree(Object value) {
    try {
      return Json.MAPPER.valueToTree(value);
    } catch (IllegalArgumentException e) {
      throw GGenException.invalid(null, e.getMessage());
    }
  }

  private static Object mediaRef(Object value) {
    if (value instanceof String path) {
      return GGenInputs.media(path);
    }
    if (value instanceof Path path) {
      return GGenInputs.media(path);
    }
    if (value instanceof List<?> list) {
      List<Object> refs = new ArrayList<>(list.size());
      for (Object item : list) {
        refs.add(mediaRef(item));
      }
      return refs;
    }
    if (value instanceof Map<?, ?> map && (map.containsKey("frames") || map.get("audio") != null)) {
      Map<Object, Object> ref = new LinkedHashMap<>(map);
      if (map.containsKey("frames")) {
        ref.put("frames", mediaRef(map.get("frames")));
      }
      if (map.get("audio") != null) {
        ref.put("audio", mediaRef(map.get("audio")));
      }
      return ref;
    }
    return value;
  }
}
