import com.fasterxml.jackson.databind.JsonNode;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;

/** Writes the class of each output type and the records of its contents. */
final class Outputs {
  /** The record of a nested object, by {@code <Output>.<property>}. */
  private static final Map<String, String> NESTED = Map.of("Video.audio", "GGenAudioTrack");

  /** The keys that {@code OutputFile} reads. */
  private static final Set<String> FILE_KEYS =
      Set.of("name", "type", "mediaType", "size", "sha256", "file");

  private final JsonNode schemas;

  /** The class of each output type. */
  final Map<String, String> classes = new TreeMap<>();

  /** The record of each schema that the contents of an output hold. */
  final Map<String, String> records = new TreeMap<>();

  Outputs(JsonNode schemas) {
    this.schemas = schemas;
    for (var output : schemas.at("/SessionOutput/discriminator/mapping").properties()) {
      String schema = Generate.refName(output.getValue().asText());
      String name = schema.substring("Session".length(), schema.length() - "Output".length());
      classes.put(output.getKey(), "GGen" + name);
      if (isJson(schemas.get(schema))) {
        records.put(name, "GGen" + name + "Content");
        hold(schemas.get(name));
      }
    }
  }

  private static boolean isJson(JsonNode schema) {
    return schema.at("/properties/mediaType/enum/0").asText().equals("application/json");
  }

  private void hold(JsonNode schema) {
    for (JsonNode ref : schema.findValues("$ref")) {
      String name = Generate.refName(ref.asText());
      if (records.putIfAbsent(name, "GGen" + name) == null) {
        hold(schemas.get(name));
      }
    }
  }

  void write(Map<String, String> files) {
    List<String> fileClasses = new ArrayList<>();
    StringBuilder cases = new StringBuilder();
    for (var output : classes.entrySet()) {
      String type = output.getValue();
      cases.append("      case ").append(Generate.quote(output.getKey())).append(" -> new ");
      cases.append(type).append("(o, moves);\n");
      String name = type.substring("GGen".length());
      JsonNode schema = schemas.get("Session" + name + "Output");
      if (schema.path("properties").has("file")) {
        fileClasses.add(type);
        files.put(type + ".java", file(output.getKey(), name, schema, files));
      }
    }
    for (var record : records.entrySet()) {
      if (Generate.DOCS.containsKey(record.getKey())) {
        continue;
      }
      JsonNode schema = schemas.get(record.getKey());
      String fallback =
          classes.containsValue("GGen" + record.getKey())
              ? "The contents of a {@link GGen" + record.getKey() + "}."
              : "A {@code " + record.getKey() + "}.";
      files.put(
          record.getValue() + ".java",
          Generate.record(
              schemas, record.getKey(), schema, record.getValue(), docs(schema, fallback)));
    }
    files.put(
        "GGenFile.java",
        Generate.HEADER
            + """
            import com.fasterxml.jackson.databind.JsonNode;

            /**
             * An output file. It is removed after {@link GGenOptions#outputTtl} or at {@link GGen#close} unless
             * saved.
             */
            public abstract sealed class GGenFile extends OutputFile permits %s {
              GGenFile(JsonNode o, Moves moves) {
                super(o, moves);
              }
            }
            """
                .formatted(String.join(", ", fileClasses)));
    files.put(
        "Outputs.java",
        Generate.HEADER
            + """
            import com.fasterxml.jackson.databind.JsonNode;

            final class Outputs {
              private Outputs() {}

              /** The output {@code o} of {@code type}, or null for an unknown one. */
              static GGenOutput decode(String type, JsonNode o, Moves moves) {
                return switch (type) {
            %s      default -> null;
                };
              }
            }
            """
                .formatted(cases));
  }

  /** The descriptions of {@code schema} and its properties, in the order of {@code required}. */
  private static List<String[]> docs(JsonNode schema, String fallback) {
    List<String[]> docs = new ArrayList<>();
    docs.add(new String[] {doc(schema, fallback)});
    for (var property : ordered(schema).entrySet()) {
      docs.add(
          new String[] {
            property.getKey(), doc(property.getValue(), "the {@code " + property.getKey() + "}")
          });
    }
    return docs;
  }

  private static String doc(JsonNode schema, String fallback) {
    String description = schema.path("description").asText();
    return description.isEmpty()
        ? fallback
        : description
            .replace("&", "&amp;")
            .replace("<", "&lt;")
            .replace(">", "&gt;")
            .replaceAll("`([^`]*)`", "{@code $1}");
  }

  private static Map<String, JsonNode> ordered(JsonNode schema) {
    Map<String, JsonNode> properties = new LinkedHashMap<>();
    schema
        .path("required")
        .forEach(key -> properties.put(key.asText(), schema.get("properties").get(key.asText())));
    schema.get("properties").properties().forEach(p -> properties.put(p.getKey(), p.getValue()));
    return properties;
  }

  /** The class of an output file. */
  private String file(String type, String name, JsonNode schema, Map<String, String> files) {
    boolean json = isJson(schema);
    StringBuilder fields = new StringBuilder();
    StringBuilder assignments = new StringBuilder();
    StringBuilder accessors = new StringBuilder();
    for (var property : ordered(schema).entrySet()) {
      String key = property.getKey();
      if (FILE_KEYS.contains(key)) {
        continue;
      }
      JsonNode s = property.getValue();
      boolean required = false;
      for (JsonNode r : schema.get("required")) {
        required |= r.asText().equals(key);
      }
      String path = name + "." + key;
      String javaType;
      if (s.path("type").asText().equals("object")) {
        javaType =
            NESTED.getOrDefault(
                path, "GGen" + name + Character.toUpperCase(key.charAt(0)) + key.substring(1));
        files.put(
            javaType + ".java",
            Generate.record(
                schemas,
                path,
                s,
                javaType,
                docs(s, "The {@code " + key + "} of a {@link GGen" + name + "}.")));
      } else {
        javaType = Generate.javaType(schemas, path, s, required);
      }
      String at = "(" + Generate.quote(key) + ")";
      String value =
          switch (javaType) {
            case "int" -> "o.path" + at + ".asInt()";
            case "long" -> "o.path" + at + ".asLong()";
            case "double" -> "o.path" + at + ".asDouble()";
            case "boolean" -> "o.path" + at + ".asBoolean()";
            case "String" -> "Json.text(o, " + Generate.quote(key) + ")";
            default -> "Json.convert(o.get" + at + ", " + javaType + ".class)";
          };
      fields.append("  private final %s %s;\n".formatted(javaType, key));
      assignments.append("    this.%s = %s;\n".formatted(key, value));
      accessors.append(
          """

            /** %s%s */
            public %s %s() {
              return %s;
            }
          """
              .formatted(
                  doc(s, "The {@code " + key + "}."),
                  required ? "" : " Null when absent.",
                  javaType,
                  key,
                  key));
    }
    if (json) {
      accessors.append(
          """

            /** Reads and parses the file. */
            public GGen%sContent read() throws IOException {
              return read(GGen%sContent.class);
            }
          """
              .formatted(name, name));
    }
    return Generate.HEADER
        + "import com.fasterxml.jackson.databind.JsonNode;\n"
        + (json ? "import java.io.IOException;\n" : "")
        + """

        /** %s */
        public final class GGen%s extends GGenFile {
        %s
          GGen%s(JsonNode o, Moves moves) {
            super(o, moves);
        %s  }
        %s}
        """
            .formatted(
                doc(schema, "An output of type {@code " + type + "}."),
                name,
                fields,
                name,
                assignments,
                accessors);
  }
}
