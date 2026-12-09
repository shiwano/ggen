import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.stream.Stream;

/** Writes the generated sources of the client from openapi.json. */
public final class Generate {
  private static final String PACKAGE = "io.github.shiwano.ggen";
  private static final String HEADER =
      "// Generated from openapi.json by `./gradlew generate`. Do not edit.\n\npackage "
          + PACKAGE
          + ";\n\n";
  private static final Map<String, String> FORMAT_CONDITIONS =
      Map.of(
          "Frames", "{@link GGenVideoFormats#images}",
          "Frame", "{@link GGenVideoFormats#image}",
          "Audio", "{@link GGenVideoFormats#audio}");
  private static final Map<String, String> OUTPUT_TYPES =
      Map.of(
          "image", "GGenImage", "images", "GGenImages", "audio", "GGenAudio", "video", "GGenVideo");

  private Generate() {}

  public static void main(String[] args) throws IOException {
    JsonNode schemas =
        new ObjectMapper().readTree(Path.of(args[0]).toFile()).at("/components/schemas");
    Path out = Path.of(args[1]).resolve(PACKAGE.replace('.', '/'));
    Files.createDirectories(out);
    try (Stream<Path> old = Files.list(out)) {
      for (Path file : old.toList()) {
        Files.delete(file);
      }
    }

    Map<String, String> files = new TreeMap<>();
    files.put("GGenErrorCode.java", errorCodes(schemas.get("ErrorCode")));

    Map<String, String> kinds = new TreeMap<>();
    schemas
        .at("/JobRequest/discriminator/mapping")
        .properties()
        .forEach(e -> {
          if (!e.getKey().equals("fetch")) {
            kinds.put(e.getKey(), refName(e.getValue().asText()));
          }
        });

    StringBuilder media = new StringBuilder(HEADER);
    media.append("import java.util.List;\nimport java.util.Map;\n\n");
    media.append("final class Kinds {\n  /** The input keys of each kind that hold files. */\n");
    media.append("  static final Map<String, List<String>> MEDIA_INPUTS =\n      Map.ofEntries(\n");
    List<String> entries = new ArrayList<>();
    for (var kind : kinds.entrySet()) {
      List<String> keys = new ArrayList<>();
      schemas.get(kind.getValue()).path("x-media-inputs").forEach(k -> keys.add(quote(k.asText())));
      entries.add(
          "          Map.entry("
              + quote(kind.getKey())
              + ", List.of("
              + String.join(", ", keys)
              + "))");
    }
    media.append(String.join(",\n", entries)).append(");\n\n  private Kinds() {}\n}\n");
    files.put("Kinds.java", media.toString());

    for (var kind : kinds.entrySet()) {
      String name = kind.getValue().substring(0, kind.getValue().length() - "Request".length());
      files.put(name + ".java", kind(kind.getKey(), name, schemas.get(kind.getValue())));
    }
    for (var file : files.entrySet()) {
      Files.writeString(out.resolve(file.getKey()), file.getValue());
    }
  }

  private static String errorCodes(JsonNode schema) {
    StringBuilder b = new StringBuilder(HEADER);
    b.append("/** The kind of a {@link GGenException}. */\npublic enum GGenErrorCode {\n");
    for (JsonNode code : schema.get("enum")) {
      b.append("  /** The server's {@code ").append(code.asText()).append("}. */\n");
      b.append("  ").append(code.asText()).append(",\n");
    }
    b.append(
        """
          /** A binary that could not be downloaded or verified, or is missing with download off. */
          BINARY_UNAVAILABLE,
          /** A ggen process that failed to start or exited. */
          PROCESS_EXITED;

          static GGenErrorCode of(String code) {
            for (GGenErrorCode value : values()) {
              if (value.name().equals(code)) {
                return value;
              }
            }
            return INTERNAL;
          }
        }
        """);
    return b.toString();
  }

  private static String kind(String kind, String name, JsonNode s) {
    JsonNode props = s.get("properties");
    String formats = props.has("formats") ? formatsType(kind, props.get("formats")) : null;

    Map<String, String> outputs = new TreeMap<>();
    Map<String, List<String>> conditions = new TreeMap<>();
    s.path("x-outputs")
        .properties()
        .forEach(o -> {
          outputs.put(o.getKey(), OUTPUT_TYPES.get(o.getValue().get("type").asText()));
          conditions
              .computeIfAbsent(o.getKey(), k -> new ArrayList<>())
              .add("{@link GGenVideoFormats#video}, the default");
        });
    boolean byFormat = s.has("x-format-outputs");
    for (JsonNode f : s.path("x-format-outputs")) {
      String condition = FORMAT_CONDITIONS.get(f.get("name").asText());
      if (condition == null) {
        throw new IllegalStateException(kind + ": unsupported x-format-outputs " + f.get("name"));
      }
      f.get("outputs")
          .properties()
          .forEach(o -> {
            String type = OUTPUT_TYPES.get(o.getValue().get("type").asText());
            String known = outputs.putIfAbsent(o.getKey(), type);
            if (known != null && !known.equals(type)) {
              throw new IllegalStateException(kind + ": output " + o.getKey() + " has two types");
            }
            conditions.computeIfAbsent(o.getKey(), k -> new ArrayList<>()).add(condition);
          });
    }

    StringBuilder b = new StringBuilder(HEADER);
    b.append("import java.util.List;\n\n");
    b.append("/** A request of {@code ").append(kind).append("}. */\n");
    b.append("public final class ").append(name).append(" extends GGenRequest<").append(name);
    b.append(".Result> {\n");
    b.append("  private Inputs inputs = new Inputs();\n  private Params params = new Params();\n");
    if (formats != null) {
      b.append("  private ").append(formats).append(" formats;\n");
    }
    b.append("  private Components components;\n\n");
    b.append("  /** An empty request. */\n  public ").append(name).append("() {}\n");
    accessors(b, name, "inputs", "Inputs", "the inputs", "");
    accessors(b, name, "params", "Params", "the params", "");
    if (formats != null) {
      accessors(b, name, "formats", formats, "the output formats", ", or null for the default");
    }
    accessors(
        b,
        name,
        "components",
        "Components",
        "the components that replace the defaults",
        ", or null");
    b.append("\n  @Override\n  com.fasterxml.jackson.databind.node.ObjectNode encode() {\n");
    b.append("    return withKind(")
        .append(quote(kind))
        .append(", Json.MAPPER.valueToTree(this));\n  }\n");
    b.append("\n  @Override\n  Result decode(GGenResult result) {\n    return new Result(\n");
    for (var output : outputs.entrySet()) {
      b.append("        result.take(").append(output.getValue()).append(".class, ");
      b.append(quote(output.getKey())).append("),\n");
    }
    b.append("        Json.convert(result.request(), ").append(name).append(".class));\n  }\n");

    fields(b, kind, "Inputs", "The inputs of {@code " + kind + "}.", props.get("inputs"));
    fields(
        b,
        kind,
        "Params",
        "The params of {@code " + kind + "}; null takes the default.",
        props.get("params"));

    b.append("\n  /** The components of {@code ")
        .append(kind)
        .append("}; null takes the default. */\n");
    b.append("  public static final class Components {\n");
    var components = new TreeMap<String, JsonNode>();
    props
        .get("components")
        .path("properties")
        .properties()
        .forEach(e -> components.put(e.getKey(), e.getValue()));
    for (var c : components.entrySet()) {
      String ref = refName(c.getValue().path("$ref").asText());
      if (!ref.equals("Component") && !ref.equals("ComponentWithLoras")) {
        throw new IllegalStateException(
            kind + ": components." + c.getKey() + ": unexpected " + ref);
      }
      b.append("    private GGen").append(ref).append(" ").append(c.getKey()).append(";\n");
    }
    b.append("\n    /** No components. */\n    public Components() {}\n");
    for (var c : components.entrySet()) {
      String type = "GGen" + refName(c.getValue().get("$ref").asText());
      property(b, "Components", c.getKey(), type, type);
    }
    b.append("  }\n");

    b.append("\n  /** The result of {@code ").append(kind).append("}.");
    if (byFormat) {
      b.append(" Only the outputs of its formats are set.");
    }
    b.append(" */\n  public static final class Result {\n");
    for (var output : outputs.entrySet()) {
      b.append("    private final ")
          .append(output.getValue())
          .append(" ")
          .append(output.getKey())
          .append(";\n");
    }
    b.append("    private final ").append(name).append(" request;\n\n    Result(");
    List<String> params = new ArrayList<>();
    for (var output : outputs.entrySet()) {
      params.add(output.getValue() + " " + output.getKey());
    }
    params.add(name + " request");
    b.append(String.join(", ", params)).append(") {\n");
    for (String output : outputs.keySet()) {
      b.append("      this.").append(output).append(" = ").append(output).append(";\n");
    }
    b.append("      this.request = request;\n    }\n");
    for (var output : outputs.entrySet()) {
      b.append("\n    /** The output {@code ").append(output.getKey()).append("}");
      if (byFormat) {
        b.append(", set with ").append(String.join(", or ", conditions.get(output.getKey())));
      }
      b.append(". */\n    public ").append(output.getValue()).append(" ").append(output.getKey());
      b.append("() {\n      return ").append(output.getKey()).append(";\n    }\n");
    }
    b.append("\n    /** The request as run, with defaults and the seed filled in. */\n");
    b.append("    public ")
        .append(name)
        .append(" request() {\n      return request;\n    }\n  }\n}\n");
    return b.toString();
  }

  private static void accessors(
      StringBuilder b, String owner, String key, String type, String doc, String absent) {
    b.append("\n  /** ").append(Character.toUpperCase(doc.charAt(0))).append(doc.substring(1));
    b.append(absent).append(". */\n");
    b.append("  public ").append(type).append(" ").append(key).append("() {\n");
    b.append("    return ").append(key).append(";\n  }\n");
    b.append("\n  /** Sets ").append(doc).append(". */\n");
    b.append("  public ")
        .append(owner)
        .append(" ")
        .append(key)
        .append("(")
        .append(type)
        .append(" ");
    b.append(key).append(") {\n    this.").append(key).append(" = ").append(key).append(";\n");
    b.append("    return this;\n  }\n");
  }

  private static void fields(StringBuilder b, String kind, String owner, String doc, JsonNode s) {
    var properties = new TreeMap<String, JsonNode>();
    s.path("properties").properties().forEach(e -> properties.put(e.getKey(), e.getValue()));
    b.append("\n  /** ")
        .append(doc)
        .append(" */\n  public static final class ")
        .append(owner)
        .append(" {\n");
    Map<String, String[]> types = new LinkedHashMap<>();
    for (var p : properties.entrySet()) {
      String[] type = fieldType(kind + "." + owner + "." + p.getKey(), p.getValue());
      types.put(p.getKey(), type);
      b.append("    private ").append(type[0]).append(" ").append(p.getKey()).append(";\n");
    }
    b.append("\n    /** No values. */\n    public ").append(owner).append("() {}\n");
    for (var t : types.entrySet()) {
      String key = t.getKey();
      String[] type = t.getValue();
      property(b, owner, key, type[0], type[1]);
      if (type[0].equals("List<GGenMedia>")) {
        b.append("\n    /** Sets {@code ").append(key).append("}. */\n");
        b.append("    public ")
            .append(owner)
            .append(" ")
            .append(key)
            .append("(GGenMedia... ")
            .append(key);
        b.append(") {\n      this.").append(key).append(" = List.of(").append(key).append(");\n");
        b.append("      return this;\n    }\n");
        b.append("\n    /** Sets {@code ")
            .append(key)
            .append("} to the files at {@code paths}. */\n");
        b.append("    public ")
            .append(owner)
            .append(" ")
            .append(key)
            .append("(String... paths) {\n");
        b.append("      this.")
            .append(key)
            .append(" = Stream.of(paths).map(GGenMedia::of).toList();\n");
        b.append("      return this;\n    }\n");
      } else if (type[0].startsWith("List<")) {
        String item = type[0].substring(5, type[0].length() - 1);
        b.append("\n    /** Sets {@code ").append(key).append("}. */\n");
        b.append("    public ").append(owner).append(" ").append(key).append("(").append(item);
        b.append("... ").append(key).append(") {\n      this.").append(key).append(" = List.of(");
        b.append(key).append(");\n      return this;\n    }\n");
      }
    }
    b.append("  }\n");
    if (types.values().stream().anyMatch(t -> t[0].equals("List<GGenMedia>"))
        && b.indexOf("import java.util.stream.Stream;") < 0) {
      int at = b.indexOf("import java.util.List;\n") + "import java.util.List;\n".length();
      b.insert(at, "import java.util.stream.Stream;\n");
    }
  }

  private static void property(
      StringBuilder b, String owner, String key, String type, String setter) {
    b.append("\n    /** The value of {@code ").append(key).append("}, or null. */\n");
    b.append("    public ").append(type).append(" ").append(key).append("() {\n");
    b.append("      return ").append(key).append(";\n    }\n");
    b.append("\n    /** Sets {@code ").append(key).append("}. */\n");
    b.append("    public ")
        .append(owner)
        .append(" ")
        .append(key)
        .append("(")
        .append(setter)
        .append(" ");
    b.append(key).append(") {\n      this.").append(key).append(" = ").append(key).append(";\n");
    b.append("      return this;\n    }\n");
  }

  /** The field type and the setter's parameter type. */
  private static String[] fieldType(String path, JsonNode s) {
    String type = s.path("type").asText();
    switch (type) {
      case "integer":
        return s.path("format").asText().equals("int64")
            ? new String[] {"Long", "long"}
            : new String[] {"Integer", "int"};
      case "number":
        return new String[] {"Double", "double"};
      case "string":
        return new String[] {"String", "String"};
      case "boolean":
        return new String[] {"Boolean", "boolean"};
      case "array":
        JsonNode items = s.get("items");
        String ref = refName(items.path("$ref").asText());
        if (ref.equals("MediaRef")) {
          return new String[] {"List<GGenMedia>", "List<GGenMedia>"};
        }
        if (ref.equals("GuideMedia")) {
          return new String[] {"List<GGenGuideMedia>", "List<GGenGuideMedia>"};
        }
        JsonNode oneOf = items.path("oneOf");
        if (oneOf.size() == 2 && oneOf.get(1).path("properties").has("frames")) {
          return new String[] {"List<GGenVideoInput>", "List<GGenVideoInput>"};
        }
        break;
      default:
        break;
    }
    throw new IllegalStateException(path + ": unsupported schema");
  }

  private static String formatsType(String kind, JsonNode s) {
    if (s.path("oneOf").size() == 4) {
      return "GGenVideoFormats";
    }
    List<String> keys = new ArrayList<>();
    s.path("properties").properties().forEach(e -> keys.add(e.getKey()));
    if (keys.equals(List.of("audio"))) {
      return "GGenAudioFormats";
    }
    if (keys.equals(List.of("image"))) {
      return "GGenImageFormats";
    }
    throw new IllegalStateException(kind + ": unsupported formats");
  }

  private static String refName(String ref) {
    return ref.substring(ref.lastIndexOf('/') + 1);
  }

  private static String quote(String s) {
    return '"' + s.replace("\\", "\\\\").replace("\"", "\\\"") + '"';
  }
}
