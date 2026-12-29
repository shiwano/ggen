import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;
import java.util.TreeSet;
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
          "VideoFrames", "{@link GGenVideoFormats#frames}",
          "Frames", "{@link GGenVideoFormats#images}",
          "Frame", "{@link GGenVideoFormats#image}",
          "Audio", "{@link GGenVideoFormats#audio}",
          "Raster", "{@link GGenVideoFormats#raster}");
  private static final Map<String, String> OUTPUT_TYPES =
      Map.ofEntries(
          Map.entry("image", "GGenImage"),
          Map.entry("images", "GGenImages"),
          Map.entry("audio", "GGenAudio"),
          Map.entry("video", "GGenVideo"),
          Map.entry("transcript", "GGenTranscript"),
          Map.entry("beats", "GGenBeats"),
          Map.entry("raster", "GGenRaster"),
          Map.entry("intrinsics", "GGenIntrinsics"),
          Map.entry("embedding", "GGenEmbedding"),
          Map.entry("detections", "GGenDetections"),
          Map.entry("shots", "GGenShots"),
          Map.entry("tracks", "GGenTracks"),
          Map.entry("poses", "GGenPoses"),
          Map.entry("faces", "GGenFaces"),
          Map.entry("caption", "GGenCaption"),
          Map.entry("classes", "GGenClasses"),
          Map.entry("trajectories", "GGenTrajectories"),
          Map.entry("cameras", "GGenCameras"));

  /** The Java record of each schema in components.schemas that is generated as one. */
  private static final Map<String, String> RECORDS =
      Map.ofEntries(
          Map.entry("Health", "GGenHealth"),
          Map.entry("HealthDevice", "GGenHealthDevice"),
          Map.entry("LoadedSession", "GGenLoadedSession"),
          Map.entry("LogRecord", "GGenLogRecord"),
          Map.entry("MediaRef", "GGenMedia"),
          Map.entry("GuideMedia", "GGenGuideMedia"),
          Map.entry("Beats", "GGenBeatsContent"),
          Map.entry("Intrinsics", "GGenIntrinsicsContent"),
          Map.entry("Embedding", "GGenEmbeddingContent"),
          Map.entry("Detections", "GGenDetectionsContent"),
          Map.entry("Detection", "GGenDetection"),
          Map.entry("Shots", "GGenShotsContent"),
          Map.entry("Shot", "GGenShot"),
          Map.entry("Tracks", "GGenTracksContent"),
          Map.entry("ObjectTrack", "GGenObjectTrack"),
          Map.entry("TrackedBox", "GGenTrackedBox"),
          Map.entry("Poses", "GGenPosesContent"),
          Map.entry("Pose", "GGenPose"),
          Map.entry("Keypoint", "GGenKeypoint"),
          Map.entry("Faces", "GGenFacesContent"),
          Map.entry("Face", "GGenFace"),
          Map.entry("Landmark", "GGenLandmark"),
          Map.entry("Caption", "GGenCaptionContent"),
          Map.entry("Classes", "GGenClassesContent"),
          Map.entry("ClassScore", "GGenClassScore"),
          Map.entry("Trajectories", "GGenTrajectoriesContent"),
          Map.entry("Trajectory", "GGenTrajectory"),
          Map.entry("TrackedPoint", "GGenTrackedPoint"),
          Map.entry("Cameras", "GGenCamerasContent"),
          Map.entry("Camera", "GGenCamera"),
          Map.entry("Point", "GGenPoint"),
          Map.entry("Box", "GGenBox"),
          Map.entry("Transcript", "GGenTranscriptContent"),
          Map.entry("TranscriptSpan", "GGenTranscriptSpan"),
          Map.entry("VideoInput", "GGenVideoInput"),
          Map.entry("Take", "GGenTake"),
          Map.entry("VoiceReference", "GGenVoiceReference"));

  /** The Java enum of a string enum, by its values. */
  private static final Map<Set<String>, String> ENUMS =
      Map.of(Set.of("cpu", "cuda", "metal", "rocm", "vulkan"), "GGenBackend");

  /**
   * The Javadoc of each record: its description, then each component in order with its description.
   */
  private static final Map<String, List<String[]>> DOCS =
      Map.ofEntries(
          Map.entry(
              "Health",
              List.of(
                  doc("The state of the server."),
                  doc("status", "{@code ready} while the server runs"),
                  doc("version", "the version of the server"),
                  doc("backend", "the backend the server runs"),
                  doc("device", "the index of the device in {@code devices} that runs jobs"),
                  doc("devices", "the devices of the backend with their free memory"),
                  doc("loaded", "the loaded model, or null"))),
          Map.entry(
              "HealthDevice",
              List.of(
                  doc("A device of the session's backend. Memory is in bytes."),
                  doc("index", "the index of the device"),
                  doc("name", "the name of the device"),
                  doc("memoryFree", "the free memory"),
                  doc("memoryTotal", "the memory"))),
          Map.entry(
              "LoadedSession",
              List.of(
                  doc("The model configuration a session holds."),
                  doc("family", "the family, such as {@code krea2}"),
                  doc("variant", "the variant, or null for the family's default"),
                  doc("configId", "the ID of the configuration"))),
          Map.entry(
              "LogRecord",
              List.of(
                  doc("A line of a job log."),
                  doc("level", "the level, such as {@code info}"),
                  doc("message", "the line"))),
          Map.entry(
              "MediaRef",
              List.of(
                  doc(
                      "An input file: a path in a request. The request of a result has the upload the"
                          + " session ran with in its place. {@link GGenInputs#media} makes one."),
                  doc("path", "the path of the file, relative to the current directory"),
                  doc("upload", "the uploaded content, {@code sha256:<hex>}"))),
          Map.entry(
              "GuideMedia",
              List.of(
                  doc("An input file placed at a frame. {@link GGenInputs#guide} makes one."),
                  doc("path", "the path of the file, relative to the current directory"),
                  doc("upload", "the uploaded content, {@code sha256:<hex>}"),
                  doc("frame", "the 0-based frame"))),
          Map.entry(
              "Beats",
              List.of(
                  doc("The contents of a {@link GGenBeats}."),
                  doc("beats", "each beat's time in seconds from the start of the audio, in order"),
                  doc("downbeats", "the beats that start a bar, in order"))),
          Map.entry(
              "Intrinsics",
              List.of(
                  doc("The contents of a {@link GGenIntrinsics}."),
                  doc(
                      "matrix",
                      "the 3×3 camera matrix in pixels, row by row; the top-left pixel is centered"
                          + " at (0.5, 0.5)"))),
          Map.entry(
              "Embedding",
              List.of(
                  doc("The contents of a {@link GGenEmbedding}."),
                  doc(
                      "vector",
                      "the vector of unit length: the dot product of two vectors is their cosine"
                          + " similarity"))),
          Map.entry(
              "Detections",
              List.of(
                  doc("The contents of a {@link GGenDetections}."),
                  doc("detections", "the objects found, by descending score"))),
          Map.entry(
              "Detection",
              List.of(
                  doc("An object found in an image."),
                  doc("box", "the region of the object"),
                  doc("label", "the name of the object's class"),
                  doc("score", "the score, from 0 to 1"))),
          Map.entry(
              "Shots",
              List.of(
                  doc("The contents of a {@link GGenShots}."),
                  doc("fps", "the frame rate of the video"),
                  doc("shots", "the shots, in order"))),
          Map.entry(
              "Shot",
              List.of(
                  doc("The frames from {@code start} up to but not including {@code end}."),
                  doc("start", "the first frame"),
                  doc("end", "the frame after the last"))),
          Map.entry(
              "Tracks",
              List.of(
                  doc("The contents of a {@link GGenTracks}."),
                  doc("fps", "the frame rate of the video"),
                  doc("tracks", "the objects, by ID"))),
          Map.entry(
              "ObjectTrack",
              List.of(
                  doc("An object followed through a video."),
                  doc("id", "the number of the object, from 1"),
                  doc("label", "the name of the object's class"),
                  doc("boxes", "where the object is, by frame"))),
          Map.entry(
              "TrackedBox",
              List.of(
                  doc("Where an object is in a frame of a video."),
                  doc("frame", "the 0-based frame"),
                  doc("score", "the score, from 0 to 1"),
                  doc("box", "the region of the object"))),
          Map.entry(
              "Poses",
              List.of(
                  doc("The contents of a {@link GGenPoses}."),
                  doc("poses", "the people, in the order of the boxes given"))),
          Map.entry(
              "Pose",
              List.of(
                  doc("A person in an image."),
                  doc("keypoints", "the 133 keypoints of COCO-WholeBody in its order"))),
          Map.entry(
              "Keypoint",
              List.of(
                  doc("A point of a body."),
                  doc("x", "the distance from the left edge of the image in pixels"),
                  doc("y", "the distance from the top edge of the image in pixels"),
                  doc("score", "the score; at 0 or below, the point has no meaning"))),
          Map.entry(
              "Faces",
              List.of(
                  doc("The contents of a {@link GGenFaces}."),
                  doc("faces", "the faces found, by descending score"))),
          Map.entry(
              "Face",
              List.of(
                  doc("A face found in an image."),
                  doc("box", "where the face is"),
                  doc(
                      "landmarks",
                      "in order, the subject's right eye, left eye, nose tip, right mouth corner and left mouth corner"),
                  doc("score", "the score, from 0 to 1"))),
          Map.entry(
              "Landmark",
              List.of(
                  doc("A point of a face."),
                  doc("x", "the distance from the left edge of the image in pixels"),
                  doc("y", "the distance from the top edge of the image in pixels"))),
          Map.entry(
              "Caption",
              List.of(
                  doc("The contents of a {@link GGenCaption}."),
                  doc("text", "what the image or video shows, in English"))),
          Map.entry(
              "Classes",
              List.of(
                  doc("The contents of a {@link GGenClasses}."),
                  doc("classes", "every class of the model, by descending score"))),
          Map.entry(
              "ClassScore",
              List.of(
                  doc("How likely a class is."),
                  doc("label", "the name of the class"),
                  doc("score", "the score, from 0 to 1; those of all classes add up to 1"))),
          Map.entry(
              "Trajectories",
              List.of(
                  doc("The contents of a {@link GGenTrajectories}."),
                  doc("fps", "the frame rate of the video"),
                  doc("trajectories", "one for each point given, in its order"))),
          Map.entry(
              "Trajectory",
              List.of(
                  doc("Where a point goes through a video."),
                  doc("positions", "one for each frame"))),
          Map.entry(
              "TrackedPoint",
              List.of(
                  doc("Where a point is in a frame of a video."),
                  doc("x", "the distance from the left edge of the frame in pixels"),
                  doc("y", "the distance from the top edge of the frame in pixels"),
                  doc(
                      "visible",
                      "whether the point is in sight; where it is not, its place is a guess"))),
          Map.entry(
              "Cameras",
              List.of(
                  doc("The contents of a {@link GGenCameras}."),
                  doc("fps", "the frame rate of the video"),
                  doc("cameras", "one for each frame"))),
          Map.entry(
              "Camera",
              List.of(
                  doc("The camera that a frame of a video was taken with."),
                  doc(
                      "intrinsics",
                      "the 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5)"),
                  doc(
                      "extrinsics",
                      "the 3×4 matrix [R | t], row by row: the point p of the world is at R p + t from the camera, X to the right, Y down and Z forward"))),
          Map.entry(
              "Point",
              List.of(
                  doc("A pixel in an image."),
                  doc("x", "the column from the left"),
                  doc("y", "the row from the top"),
                  doc("foreground", "whether the pixel belongs to the subject, or null for true"))),
          Map.entry(
              "Box",
              List.of(
                  doc("The region [x0, x1) × [y0, y1) in an image."),
                  doc("x0", "the left edge"),
                  doc("y0", "the top edge"),
                  doc("x1", "the right edge, exclusive"),
                  doc("y1", "the bottom edge, exclusive"))),
          Map.entry(
              "Transcript",
              List.of(
                  doc("The contents of a {@link GGenTranscript}."),
                  doc("text", "the text"),
                  doc("language", "the language's code, or null when no speech was heard"),
                  doc(
                      "spans",
                      "the parts in order, each a word, a character, a tokenizer piece or a speaker's"
                          + " turn by the family and the language"))),
          Map.entry(
              "TranscriptSpan",
              List.of(
                  doc("A part of a {@link GGenTranscriptContent}."),
                  doc("text", "the text"),
                  doc("start", "the start in seconds from the start of the audio"),
                  doc("end", "the end in seconds from the start of the audio"),
                  doc(
                      "speaker",
                      "the speaker's label, or null when the family does not tell speakers apart"))),
          Map.entry(
              "VideoInput",
              List.of(
                  doc(
                      "An input video: a WebM file, or frames at a frame rate with an optional audio"
                          + " file. {@link GGenInputs#video} and {@link GGenInputs#frames} make one."),
                  doc("path", "the path of a WebM file"),
                  doc("upload", "the uploaded WebM file, {@code sha256:<hex>}"),
                  doc("frames", "the frames"),
                  doc("fps", "the frame rate of the frames"),
                  doc("audio", "the audio of the frames, or null"))),
          Map.entry(
              "Take",
              List.of(
                  doc("An earlier take. {@link GGenInputs#take} makes one."),
                  doc("text", "the take's prompt"),
                  doc("audio", "the take's audio"))),
          Map.entry(
              "VoiceReference",
              List.of(
                  doc("A voice sample. {@link GGenInputs#voiceReference} makes one."),
                  doc("audio", "the voice"),
                  doc("text", "what the voice says, or null"))));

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
    for (var r : RECORDS.entrySet()) {
      files.put(r.getValue() + ".java", record(schemas, r.getKey(), r.getValue()));
    }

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

  private static String[] doc(String... doc) {
    return doc;
  }

  /**
   * A record of an object schema. The components of a oneOf's branches are merged into it, and
   * those that are required only in a branch are nullable.
   */
  private static String record(JsonNode schemas, String name, String type) {
    Map<String, JsonNode> props = new LinkedHashMap<>();
    Set<String> required = new HashSet<>();
    collect(schemas, schemas.get(name), props, required, false);
    List<String[]> docs = DOCS.get(name);
    Set<String> documented = new TreeSet<>();
    docs.subList(1, docs.size()).forEach(d -> documented.add(d[0]));
    if (!documented.equals(new TreeSet<>(props.keySet()))) {
      throw new IllegalStateException(name + ": components " + props.keySet() + " are not in DOCS");
    }

    StringBuilder b = new StringBuilder(HEADER);
    List<String> components = new ArrayList<>();
    for (String[] d : docs.subList(1, docs.size())) {
      String path = name + "." + d[0];
      components.add(
          javaType(schemas, path, props.get(d[0]), required.contains(d[0])) + " " + d[0]);
    }
    if (components.stream().anyMatch(c -> c.startsWith("List<"))) {
      b.append("import java.util.List;\n\n");
    }
    b.append("/**\n * ").append(docs.get(0)[0]).append("\n *\n");
    for (String[] d : docs.subList(1, docs.size())) {
      b.append(" * @param ").append(d[0]).append(" ").append(d[1]).append("\n");
    }
    b.append(" */\npublic record ").append(type).append("(");
    b.append(String.join(", ", components)).append(") {}\n");
    return b.toString();
  }

  private static void collect(
      JsonNode schemas,
      JsonNode s,
      Map<String, JsonNode> props,
      Set<String> required,
      boolean branch) {
    if (s.has("$ref")) {
      collect(schemas, schemas.get(refName(s.get("$ref").asText())), props, required, branch);
      return;
    }
    s.path("properties").properties().forEach(e -> props.putIfAbsent(e.getKey(), e.getValue()));
    if (!branch) {
      s.path("required").forEach(r -> required.add(r.asText()));
    }
    for (JsonNode one : s.path("oneOf")) {
      collect(schemas, one, props, required, true);
    }
  }

  /** The Java type of a component, primitive when it is required and not nullable. */
  private static String javaType(JsonNode schemas, String path, JsonNode s, boolean primitive) {
    if (s.has("$ref")) {
      String ref = refName(s.get("$ref").asText());
      String record = RECORDS.get(ref);
      return record != null ? record : javaType(schemas, path, schemas.get(ref), primitive);
    }
    if (s.has("oneOf")) {
      List<JsonNode> some = new ArrayList<>();
      s.get("oneOf")
          .forEach(o -> {
            if (!o.path("type").asText().equals("null")) {
              some.add(o);
            }
          });
      if (some.size() == 1) {
        return javaType(schemas, path, some.get(0), false);
      }
    }
    String type = s.path("type").asText();
    if (s.path("type").isArray()) {
      List<String> types = new ArrayList<>();
      s.get("type")
          .forEach(t -> {
            if (!t.asText().equals("null")) {
              types.add(t.asText());
            }
          });
      if (types.size() == 1) {
        type = types.get(0);
        primitive = false;
      }
    }
    switch (type) {
      case "string":
        if (s.has("enum")) {
          Set<String> values = new TreeSet<>();
          s.get("enum").forEach(v -> values.add(v.asText()));
          return ENUMS.getOrDefault(values, "String");
        }
        return "String";
      case "integer":
        boolean int64 = s.path("format").asText().equals("int64");
        return primitive ? (int64 ? "long" : "int") : (int64 ? "Long" : "Integer");
      case "number":
        return primitive ? "double" : "Double";
      case "boolean":
        return primitive ? "boolean" : "Boolean";
      case "array":
        return "List<" + javaType(schemas, path, s.get("items"), false) + ">";
      default:
        throw new IllegalStateException(path + ": unsupported schema");
    }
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
      if (conditions.get(output.getKey()).size() <= s.path("x-format-outputs").size()) {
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
            .append(" = Stream.of(paths).map(GGenInputs::media).toList();\n");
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
    String record = RECORDS.get(refName(s.path("$ref").asText()));
    if (record != null) {
      return new String[] {record, record};
    }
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
        String item = RECORDS.get(refName(items.path("$ref").asText()));
        if (items.path("type").asText().equals("integer")) {
          item = "Integer";
        }
        if (item != null) {
          String list = "List<" + item + ">";
          return new String[] {list, list};
        }
        break;
      default:
        break;
    }
    throw new IllegalStateException(path + ": unsupported schema");
  }

  private static String formatsType(String kind, JsonNode s) {
    if (s.path("oneOf").size() >= 3) {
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
    if (keys.equals(List.of("transcript"))
        || keys.equals(List.of("beats"))
        || keys.equals(List.of("raster"))
        || keys.equals(List.of("embedding"))
        || keys.equals(List.of("detections"))
        || keys.equals(List.of("shots"))
        || keys.equals(List.of("tracks"))
        || keys.equals(List.of("poses"))
        || keys.equals(List.of("faces"))
        || keys.equals(List.of("caption"))
        || keys.equals(List.of("classes"))
        || keys.equals(List.of("trajectories"))) {
      return null;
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
