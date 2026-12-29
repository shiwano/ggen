// Generates src/GGen/Kinds.g.cs from openapi.json.
#:property PublishAot=false
#:property RestorePackagesWithLockFile=false
#:property GenerateDocumentationFile=true
#:property NoWarn=CS1591
using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;

var root = Directory.GetCurrentDirectory();
while (!File.Exists(Path.Combine(root, "openapi.json")))
{
    root = Path.GetDirectoryName(root) ?? throw new InvalidOperationException("no openapi.json above the current directory");
}
using var spec = JsonDocument.Parse(File.ReadAllBytes(Path.Combine(root, "openapi.json")));
var schemas = spec.RootElement.GetProperty("components").GetProperty("schemas");
var output = Path.Combine(root, "clients/csharp/src/GGen/Kinds.g.cs");
File.WriteAllText(output, Generator.Generate(schemas).Replace("\r\n", "\n"));

static class Generator
{
    static readonly Dictionary<string, string> OutputTypes = new()
    {
        ["image"] = "GGenImage",
        ["images"] = "GGenImages",
        ["audio"] = "GGenAudio",
        ["video"] = "GGenVideo",
        ["transcript"] = "GGenTranscript",
        ["beats"] = "GGenBeats",
        ["raster"] = "GGenRaster",
        ["intrinsics"] = "GGenIntrinsics",
        ["embedding"] = "GGenEmbedding",
        ["detections"] = "GGenDetections",
        ["shots"] = "GGenShots",
        ["tracks"] = "GGenTracks",
        ["poses"] = "GGenPoses",
        ["faces"] = "GGenFaces",
        ["caption"] = "GGenCaption",
        ["classes"] = "GGenClasses",
        ["trajectories"] = "GGenTrajectories",
        ["cameras"] = "GGenCameras",
    };

    /// <summary>The formats type of an operation whose formats have this one key.</summary>
    static readonly Dictionary<string, string> FormatsTypes = new()
    {
        ["audio"] = "GGenAudioFormats",
        ["image"] = "GGenImageFormats",
        ["transcript"] = "GGenTranscriptFormats",
        ["beats"] = "GGenBeatsFormats",
        ["raster"] = "GGenRasterFormats",
        ["embedding"] = "GGenEmbeddingFormats",
        ["detections"] = "GGenDetectionsFormats",
        ["shots"] = "GGenShotsFormats",
        ["tracks"] = "GGenTracksFormats",
        ["poses"] = "GGenPosesFormats",
        ["faces"] = "GGenFacesFormats",
        ["caption"] = "GGenCaptionFormats",
        ["classes"] = "GGenClassesFormats",
        ["trajectories"] = "GGenTrajectoriesFormats",
    };

    /// <summary>
    /// The schemas generated as types, each a partial record whose constructors and conversions are
    /// hand-written. An input type is mutable and written to requests.
    /// </summary>
    static readonly (string Schema, string Type, bool Input, string? Doc)[] SchemaTypes =
    [
        ("Health", "GGenHealth", false, "The state of the server."),
        ("HealthDevice", "GGenHealthDevice", false, "A device of the session's backend."),
        ("LoadedSession", "GGenLoadedSession", false, "The model configuration a session holds."),
        ("LogRecord", "GGenLogRecord", false, null),
        ("MediaRef", "GGenMedia", true,
            "An input file: <see cref=\"Path\"/> in a request. The request of a result has <see cref=\"Upload\"/>, the uploaded content the session ran with, in its place."),
        ("GuideMedia", "GGenGuideMedia", true, "An input file placed at a frame."),
        ("VideoInput", "GGenVideoInput", true,
            "A WebM file (<see cref=\"File\"/>), or <see cref=\"Frames\"/> with their frame rate and an optional audio track."),
        ("Take", "GGenTake", true, "An earlier take: its text and its audio."),
        ("VoiceReference", "GGenVoiceReference", true, "A voice sample: its audio and what it says."),
        ("Transcript", "GGenTranscriptContent", false, "The contents of a <see cref=\"GGenTranscript\"/>."),
        ("TranscriptSpan", "GGenTranscriptSpan", false, "A part of a transcript: a word, a character, a tokenizer piece or a speaker's turn."),
        ("Beats", "GGenBeatsContent", false, "The contents of a <see cref=\"GGenBeats\"/>."),
        ("Intrinsics", "GGenIntrinsicsContent", false, "The contents of a <see cref=\"GGenIntrinsics\"/>."),
        ("Embedding", "GGenEmbeddingContent", false, "The contents of a <see cref=\"GGenEmbedding\"/>."),
        ("Detections", "GGenDetectionsContent", false, "The contents of a <see cref=\"GGenDetections\"/>."),
        ("Detection", "GGenDetection", false, "An object found in an image."),
        ("Shots", "GGenShotsContent", false, "The contents of a <see cref=\"GGenShots\"/>."),
        ("Shot", "GGenShot", false, "The frames from <see cref=\"Start\"/> up to but not including <see cref=\"End\"/>."),
        ("Tracks", "GGenTracksContent", false, "The contents of a <see cref=\"GGenTracks\"/>."),
        ("ObjectTrack", "GGenObjectTrack", false, "An object followed through a video."),
        ("TrackedBox", "GGenTrackedBox", false, "Where an object is in a frame of a video."),
        ("Poses", "GGenPosesContent", false, "The contents of a <see cref=\"GGenPoses\"/>."),
        ("Pose", "GGenPose", false, "A person in an image."),
        ("Keypoint", "GGenKeypoint", false, "A point of a body."),
        ("Faces", "GGenFacesContent", false, "The contents of a <see cref=\"GGenFaces\"/>."),
        ("Face", "GGenFace", false, "A face found in an image."),
        ("Landmark", "GGenLandmark", false, "A point of a face."),
        ("Caption", "GGenCaptionContent", false, "The contents of a <see cref=\"GGenCaption\"/>."),
        ("Classes", "GGenClassesContent", false, "The contents of a <see cref=\"GGenClasses\"/>."),
        ("ClassScore", "GGenClassScore", false, "How likely a class is."),
        ("Trajectories", "GGenTrajectoriesContent", false, "The contents of a <see cref=\"GGenTrajectories\"/>."),
        ("Trajectory", "GGenTrajectory", false, "Where a point goes through a video."),
        ("TrackedPoint", "GGenTrackedPoint", false, "Where a point is in a frame of a video."),
        ("Cameras", "GGenCamerasContent", false, "The contents of a <see cref=\"GGenCameras\"/>."),
        ("Camera", "GGenCamera", false, "The camera that a frame of a video was taken with."),
        ("Point", "GGenPoint", true, "A pixel of an image."),
        ("Box", "GGenBox", true, "A region of an image."),
    ];

    /// <summary>The property that holds a <c>oneOf</c> branch that is a <c>$ref</c>, by the schema it refers to.</summary>
    static readonly Dictionary<string, string> RefBranchNames = new() { ["MediaRef"] = "File" };

    static readonly Dictionary<string, string> PropertyDocs = new()
    {
        ["LoadedSession.variant"] = "Null for the family's default variant.",
        ["MediaRef.path"] = "A file, made absolute against the current directory when the request is written.",
        ["GuideMedia.path"] = "A file, made absolute against the current directory when the request is written.",
    };

    static readonly string[] BackendValues = ["cuda", "rocm", "vulkan", "metal", "cpu"];

    /// <summary>
    /// The value of each <c>GGenErrorCode</c> is its index here, so that a caller compiled
    /// against an older package reads the same code. Append a new code; never reorder or remove one.
    /// </summary>
    static readonly string[] ErrorCodeValues =
    [
        "INTERNAL",
        "INPUT_INVALID",
        "UNSUPPORTED",
        "MODEL_UNAVAILABLE",
        "NOT_FOUND",
        "JOB_CONFLICT",
        "UNAUTHORIZED",
        "PAYLOAD_TOO_LARGE",
        "REQUEST_TIMEOUT",
        "OUT_OF_MEMORY",
        "CANCELLED",
        "VERSION_MISMATCH",
        "BINARY_UNAVAILABLE",
        "PROCESS_EXITED",
        "PROVIDER_FAILED",
        "SERVER_STOPPING",
    ];

    public static string Generate(JsonElement schemas)
    {
        var b = new StringBuilder();
        b.Append("""
            // <auto-generated>
            // Code generated from openapi.json by scripts/Generate.cs. DO NOT EDIT.
            // </auto-generated>
            #nullable enable

            using System.Text.Json;

            namespace GGen;


            """);

        var known = schemas.GetProperty("ErrorCode").GetProperty("enum").EnumerateArray().Select(c => c.GetString()!)
            .Concat(["BINARY_UNAVAILABLE", "PROCESS_EXITED"]).ToHashSet();
        if (known.FirstOrDefault(code => !ErrorCodeValues.Contains(code)) is { } missing)
        {
            throw new InvalidOperationException($"{missing}: append it to ErrorCodeValues in scripts/Generate.cs");
        }
        var codes = ErrorCodeValues.Where(known.Contains).ToList();
        b.Append("""
            /// <summary>
            /// The kind of a <see cref="GGenException"/>: one of the server's error codes,
            /// <see cref="BinaryUnavailable"/> or <see cref="ProcessExited"/>.
            /// </summary>
            public enum GGenErrorCode
            {

            """);
        foreach (var code in codes)
        {
            b.Append($"    {Pascal(code.ToLowerInvariant(), '_')} = {Array.IndexOf(ErrorCodeValues, code)},\n");
        }
        b.Append("}\n\ninternal static class ErrorCodes\n{\n    public static string Name(GGenErrorCode code) => code switch\n    {\n");
        foreach (var code in codes)
        {
            b.Append($"        GGenErrorCode.{Pascal(code.ToLowerInvariant(), '_')} => \"{code}\",\n");
        }
        b.Append("        _ => \"INTERNAL\",\n    };\n\n    /// <summary>The code of <paramref name=\"name\"/>, <see cref=\"GGenErrorCode.Internal\"/> for one this package does not know.</summary>\n    public static GGenErrorCode Parse(string name) => name switch\n    {\n");
        foreach (var code in codes)
        {
            b.Append($"        \"{code}\" => GGenErrorCode.{Pascal(code.ToLowerInvariant(), '_')},\n");
        }
        b.Append("        _ => GGenErrorCode.Internal,\n    };\n}\n");

        foreach (var (schema, type, input, doc) in SchemaTypes)
        {
            WriteSchemaType(b, schema, type, input, doc, schemas);
        }

        var kinds = schemas.GetProperty("JobRequest").GetProperty("discriminator").GetProperty("mapping").EnumerateObject()
            .Where(p => p.Name != "fetch")
            .Select(p => (Kind: p.Name, Schema: RefName(p.Value.GetString()!)))
            .OrderBy(k => k.Kind, StringComparer.Ordinal)
            .ToList();

        b.Append("\ninternal static class MediaInputs\n{\n    /// <summary>The input keys of <paramref name=\"kind\"/> that hold files.</summary>\n    public static string[] Of(string kind) => kind switch\n    {\n");
        foreach (var (kind, schema) in kinds)
        {
            var keys = schemas.GetProperty(schema).GetProperty("x-media-inputs").EnumerateArray().Select(k => $"\"{k.GetString()}\"").ToList();
            if (keys.Count > 0)
            {
                b.Append($"        \"{kind}\" => [{string.Join(", ", keys)}],\n");
            }
        }
        b.Append("        _ => [],\n    };\n}\n");

        foreach (var (kind, schema) in kinds)
        {
            WriteKind(b, kind, schema[..^"Request".Length], schemas.GetProperty(schema));
        }
        return b.ToString();
    }

    static void WriteKind(StringBuilder b, string kind, string name, JsonElement s)
    {
        var props = s.GetProperty("properties");
        string? formats = null;
        if (props.TryGetProperty("formats", out var f))
        {
            if (f.TryGetProperty("oneOf", out var oneOf)
                && string.Join(" ", oneOf.EnumerateArray().Select(v => string.Join(",", Sorted(v.GetProperty("properties")).Select(p => p.Name))))
                    is "frames,video images frame,image audio" or "frames,video images frame,image raster" or "frames,video images frame,image")
            {
                formats = "GGenVideoFormats";
            }
            else if (f.TryGetProperty("properties", out var fp) && fp.EnumerateObject().Select(p => p.Name).ToList() is [var single]
                && FormatsTypes.TryGetValue(single, out var singleFormats))
            {
                formats = singleFormats;
            }
            else
            {
                throw new InvalidOperationException($"{kind}: unsupported formats");
            }
        }

        var variants = s.TryGetProperty("x-format-outputs", out var fo) ? fo.EnumerateArray().ToList() : [];
        if (variants.Count > 0 && formats != "GGenVideoFormats")
        {
            throw new InvalidOperationException($"{kind}: format outputs without video formats");
        }
        var outputs = new SortedDictionary<string, (string Type, bool Required, string? Doc)>(StringComparer.Ordinal);
        var defaults = s.GetProperty("x-outputs");
        foreach (var o in variants.Select(v => v.GetProperty("outputs")).Prepend(defaults).SelectMany(v => v.EnumerateObject()))
        {
            var type = OutputTypes.TryGetValue(o.Value.GetProperty("type").GetString()!, out var t)
                ? t
                : throw new InvalidOperationException($"{kind}: output {o.Name} of unknown type");
            if (outputs.TryGetValue(o.Name, out var known))
            {
                if (known.Type != type)
                {
                    throw new InvalidOperationException($"{kind}: output {o.Name} of two types");
                }
                continue;
            }
            var having = variants.ToLookup(v => v.GetProperty("outputs").TryGetProperty(o.Name, out _));
            var byDefault = defaults.TryGetProperty(o.Name, out _);
            var always = byDefault && !having[false].Any();
            var required = always && o.Value.TryGetProperty("required", out var r) && r.GetBoolean();
            var keys = having[!byDefault].Select(v => v.GetProperty("key").GetString()! switch
            {
                "image" when !byDefault => "<see cref=\"GGenVideoFormats.Image\"/> and <see cref=\"GGenVideoFormats.Frame\"/>",
                var key => $"<see cref=\"GGenVideoFormats.{Pascal(key, '_')}\"/>",
            });
            outputs[o.Name] = (type, required, always ? null : $"{(byDefault ? "Without" : "With")} {string.Join(" or ", keys)}.");
        }

        b.Append($$"""

            /// <summary>A request of <c>{{kind}}</c>.</summary>
            public sealed class {{name}} : GGenRequest<{{name}}Result>
            {
                public {{name}}Inputs Inputs { get; set; } = new();

                public {{name}}Params Params { get; set; } = new();

            """);
        b.Append('\n');
        if (formats != null)
        {
            b.Append($"    public {formats} Formats {{ get; set; }} = new();\n\n");
        }
        b.Append($$"""
                public {{name}}Components Components { get; set; } = new();

                internal override void Write(Utf8JsonWriter w)
                {
                    w.WriteStartObject();
                    w.WriteString("kind", "{{kind}}");
                    w.WritePropertyName("inputs");
                    Inputs.Write(w);
                    w.WritePropertyName("params");
                    Params.Write(w);

            """);
        if (formats != null)
        {
            b.Append("""
                        if (!Formats.IsDefault)
                        {
                            w.WritePropertyName("formats");
                            Formats.Write(w);
                        }

                """);
        }
        b.Append($$"""
                    if (!Components.IsDefault)
                    {
                        w.WritePropertyName("components");
                        Components.Write(w);
                    }
                    w.WriteEndObject();
                }

                internal static {{name}} Read(JsonElement e) => new()
                {
                    Inputs = {{name}}Inputs.Read(Json.Get(e, "inputs")),
                    Params = {{name}}Params.Read(Json.Get(e, "params")),

            """);
        if (formats != null)
        {
            b.Append($"        Formats = {formats}.Read(Json.Get(e, \"formats\")),\n");
        }
        b.Append($$"""
                    Components = {{name}}Components.Read(Json.Get(e, "components")),
                };

                internal override {{name}}Result Decode(GGenRawResult result) => new(

            """);
        foreach (var (key, (type, required, _)) in outputs)
        {
            b.Append($"        result.{(required ? "Take" : "TakeOptional")}<{type}>(\"{key}\"),\n");
        }
        b.Append("        Read(result.RequestElement));\n}\n");

        WriteFields(b, $"{name}Inputs", $"The inputs of <c>{kind}</c>.", props.GetProperty("inputs"));
        WriteFields(b, $"{name}Params", $"The params of <c>{kind}</c>; <c>null</c> takes the default.", props.GetProperty("params"));
        WriteComponents(b, kind, name, props.GetProperty("components"));

        var summary = variants.Count > 0
            ? $"The result of <c>{kind}</c>; <see cref=\"{name}.Formats\"/> chooses which output it has."
            : $"The result of <c>{kind}</c>.";
        b.Append($$"""

            /// <summary>{{summary}}</summary>
            public sealed class {{name}}Result
            {
                internal {{name}}Result(
            """);
        b.Append(string.Join(", ", outputs.Select(o => $"{o.Value.Type}{(o.Value.Required ? "" : "?")} {Camel(o.Key)}")));
        b.Append($", {name} request)\n    {{\n");
        foreach (var key in outputs.Keys)
        {
            b.Append($"        {Pascal(key, '_')} = {Camel(key)};\n");
        }
        b.Append("        Request = request;\n    }\n");
        foreach (var (key, (type, required, doc)) in outputs)
        {
            if (doc != null)
            {
                b.Append($"\n    /// <summary>{doc}</summary>");
            }
            b.Append($"\n    public {type}{(required ? "" : "?")} {Pascal(key, '_')} {{ get; }}\n");
        }
        b.Append($$"""

                /// <summary>The request as run, with defaults and the seed filled in.</summary>
                public {{name}} Request { get; }
            }

            """);
    }

    static void WriteFields(StringBuilder b, string typeName, string doc, JsonElement s)
    {
        var required = s.TryGetProperty("required", out var r) ? r.EnumerateArray().Select(k => k.GetString()!).ToHashSet() : [];
        var fields = Sorted(s.GetProperty("properties"))
            .Select(p => (Key: p.Name, Field: Field($"{typeName}.{p.Name}", p.Value), Required: required.Contains(p.Name)))
            .ToList();
        b.Append($"\n/// <summary>{doc}</summary>\npublic sealed class {typeName}\n{{\n");
        foreach (var (key, field, isRequired) in fields)
        {
            var type = field.Item is not null ? $"List<{field.Item}>" : isRequired ? field.Type : $"{field.Type}?";
            var init = field.Item is not null ? " = [];" : isRequired && field.Type == "string" ? " = \"\";" : isRequired && field.Object ? " = new();" : "";
            b.Append($"    public {type} {Pascal(key, '_')} {{ get; set; }}{init}\n\n");
        }
        b.Append("    internal void Write(Utf8JsonWriter w)\n    {\n        w.WriteStartObject();\n");
        foreach (var (key, field, isRequired) in fields)
        {
            var prop = Pascal(key, '_');
            if (field.Item is not null)
            {
                var write = $"Json.List(w, \"{key}\", {prop}, (w, x) => {field.ItemWrite ?? "x.Write(w)"});";
                b.Append(isRequired ? $"        {write}\n" : $"        if ({prop}.Count > 0)\n        {{\n            {write}\n        }}\n");
            }
            else if (field.Object)
            {
                var write = $"w.WritePropertyName(\"{key}\");\n{{0}}{prop}.Write(w);";
                b.Append(isRequired ? $"        {string.Format(write, "        ")}\n" : $"        if ({prop} != null)\n        {{\n            {string.Format(write, "            ")}\n        }}\n");
            }
            else if (isRequired)
            {
                b.Append($"        w.{field.Writer}(\"{key}\", {prop});\n");
            }
            else
            {
                var value = field.Type == "string" ? prop : $"{prop}.Value";
                b.Append($"        if ({prop} != null)\n        {{\n            w.{field.Writer}(\"{key}\", {value});\n        }}\n");
            }
        }
        b.Append("        w.WriteEndObject();\n    }\n\n");
        b.Append($"    internal static {typeName} Read(JsonElement e) => new()\n    {{\n");
        foreach (var (key, field, isRequired) in fields)
        {
            var read = field.Item is not null ? $"Json.List(e, \"{key}\", {field.ItemRead ?? $"{field.Item}.Read"})"
                : field.Object ? $"Json.Object(e, \"{key}\", {field.Type}.Read){(isRequired ? " ?? new()" : "")}"
                : $"Json.{(isRequired ? "" : "Opt")}{field.Reader}(e, \"{key}\")";
            b.Append($"        {Pascal(key, '_')} = {read},\n");
        }
        b.Append("    };\n}\n");
    }

    static void WriteComponents(StringBuilder b, string kind, string name, JsonElement s)
    {
        var components = Sorted(s.GetProperty("properties")).Select(p =>
        {
            var r = RefName(p.Value.GetProperty("$ref").GetString()!);
            var type = r switch
            {
                "Component" => "GGenComponent",
                "ComponentWithLoras" => "GGenComponentWithLoras",
                _ => throw new InvalidOperationException($"{kind}: components.{p.Name}: unexpected {r}"),
            };
            return (Key: p.Name, Type: type);
        }).ToList();
        b.Append($"\n/// <summary>The components of <c>{kind}</c>; <c>null</c> takes the default.</summary>\npublic sealed class {name}Components\n{{\n");
        foreach (var (key, type) in components)
        {
            b.Append($"    public {type}? {Pascal(key, '_')} {{ get; set; }}\n\n");
        }
        var isDefault = components.Count == 0 ? "true" : string.Join(" && ", components.Select(c => $"{Pascal(c.Key, '_')} == null"));
        b.Append($"    internal bool IsDefault => {isDefault};\n\n");
        b.Append("    internal void Write(Utf8JsonWriter w)\n    {\n        w.WriteStartObject();\n");
        foreach (var (key, _) in components)
        {
            var prop = Pascal(key, '_');
            b.Append($"        if ({prop} != null)\n        {{\n            w.WritePropertyName(\"{key}\");\n            {prop}.Write(w);\n        }}\n");
        }
        b.Append("        w.WriteEndObject();\n    }\n\n");
        b.Append($"    internal static {name}Components Read(JsonElement e) => new()\n    {{\n");
        foreach (var (key, type) in components)
        {
            b.Append($"        {Pascal(key, '_')} = Json.Object(e, \"{key}\", {type}.Read),\n");
        }
        b.Append("    };\n}\n");
    }

    record FieldType(string Type, string Writer, string Reader, string? Item = null, bool Object = false, string? ItemWrite = null, string? ItemRead = null);

    static FieldType Field(string path, JsonElement s)
    {
        if (s.TryGetProperty("$ref", out var reference) && TypeOf(RefName(reference.GetString()!)) is { } schemaType)
        {
            return new(schemaType, "", "", Object: true);
        }
        var type = !s.TryGetProperty("type", out var t) ? null
            : t.ValueKind == JsonValueKind.Array ? NonNullTypes(t).SingleOrDefault()
            : t.GetString();
        var format = s.TryGetProperty("format", out var f) ? f.GetString() : null;
        switch (type)
        {
            case "integer" when format == "int64":
                return new("long", "WriteNumber", "Long");
            case "integer":
                return new("int", "WriteNumber", "Int");
            case "number":
                return new("double", "WriteNumber", "Double");
            case "string":
                return new("string", "WriteString", "String");
            case "boolean":
                return new("bool", "WriteBoolean", "Bool");
            case "array":
                var items = s.GetProperty("items");
                if (items.TryGetProperty("$ref", out var r) && TypeOf(RefName(r.GetString()!)) is { } item)
                {
                    return new("", "", "", item);
                }
                if (Field(path, items) is { Type: "int" })
                {
                    return new("", "", "", "int", ItemWrite: "w.WriteNumberValue(x)", ItemRead: "x => x.GetInt32()");
                }
                throw new InvalidOperationException($"{path}: unsupported schema");
            default:
                throw new InvalidOperationException($"{path}: unsupported schema");
        }
    }

    static IEnumerable<string?> NonNullTypes(JsonElement types) =>
        types.EnumerateArray().Select(x => x.GetString()).Where(x => x != "null");

    static string? TypeOf(string schema) => SchemaTypes.FirstOrDefault(t => t.Schema == schema).Type;

    /// <summary>A property of a generated schema type: <see cref="Read"/> reads it from <c>e</c>, <see cref="Write"/> writes it to <c>w</c>.</summary>
    record Property(string Key, string Name, string Type, bool Nullable, string Read, string Write, string? Doc);

    /// <summary>
    /// Writes the record of <paramref name="schema"/>. A <c>oneOf</c> of objects becomes one record with
    /// each branch's properties nullable; a branch that is a <c>$ref</c> is a property, written in place
    /// of the object when set.
    /// </summary>
    static void WriteSchemaType(StringBuilder b, string schema, string type, bool input, string? doc, JsonElement schemas)
    {
        var s = schemas.GetProperty(schema);
        var required = Required(s);
        var properties = Sorted(s.TryGetProperty("properties", out var p) ? p : default)
            .Select(q => ReadProperty(schema, q.Name, q.Value, required.Contains(q.Name), input, schemas))
            .ToList();
        Property? inline = null;
        var discriminators = new List<string>();
        foreach (var branch in s.TryGetProperty("oneOf", out var oneOf) ? oneOf.EnumerateArray().ToList() : [])
        {
            if (branch.TryGetProperty("$ref", out var r))
            {
                var target = RefName(r.GetString()!);
                if (inline != null || !RefBranchNames.TryGetValue(target, out var name) || TypeOf(target) is not { } t)
                {
                    throw new InvalidOperationException($"{schema}: unsupported oneOf branch {target}");
                }
                inline = new(name, name, $"{t}?", true, $"{t}.Read(e)", $"{name}.Write(w);", Doc(branch));
                continue;
            }
            foreach (var q in Sorted(branch.TryGetProperty("properties", out var bp) ? bp : default))
            {
                if (properties.Any(x => x.Key == q.Name))
                {
                    throw new InvalidOperationException($"{schema}: {q.Name} in more than one oneOf branch");
                }
                properties.Add(ReadProperty(schema, q.Name, q.Value, false, input, schemas));
            }
            discriminators.AddRange(Required(branch));
        }
        properties = [.. properties.OrderBy(x => x.Key, StringComparer.Ordinal)];

        var summary = doc ?? Doc(s) ?? throw new InvalidOperationException($"{schema}: no doc");
        b.Append($"\n/// <summary>{summary}</summary>\npublic sealed partial record {type}\n{{\n");
        var accessor = input ? "set" : "init";
        foreach (var x in inline is null ? properties : [inline, .. properties])
        {
            if (x.Doc != null)
            {
                b.Append($"    /// <summary>{x.Doc}</summary>\n");
            }
            var init = x.Nullable ? "" : x.Type == "string" ? " = \"\";" : x.Read.EndsWith(" ?? new()", StringComparison.Ordinal) ? " = new();" : x.Type.StartsWith("IReadOnlyList<", StringComparison.Ordinal) || x.Type.StartsWith("List<", StringComparison.Ordinal) ? " = [];" : "";
            b.Append($"    public {x.Type} {x.Name} {{ get; {accessor}; }}{init}\n\n");
        }

        if (input)
        {
            b.Append("    internal void Write(Utf8JsonWriter w)\n    {\n");
            if (inline != null)
            {
                var unset = string.Concat(properties.Where(x => discriminators.Contains(x.Key)).Select(x => $" && {x.Name} == null"));
                b.Append($"        if ({inline.Name} != null{unset})\n        {{\n            {inline.Write}\n            return;\n        }}\n");
            }
            b.Append("        w.WriteStartObject();\n");
            foreach (var x in properties)
            {
                var write = x.Write.Replace("\n", x.Nullable ? "\n            " : "\n        ");
                b.Append(x.Nullable ? $"        if ({x.Name} != null)\n        {{\n            {write}\n        }}\n" : $"        {write}\n");
            }
            b.Append("        w.WriteEndObject();\n    }\n\n");
        }

        string Fields(string indent) => string.Concat(properties.Select(x => $"{indent}{x.Name} = {x.Read},\n"));
        if (inline != null)
        {
            if (discriminators.Count == 0)
            {
                throw new InvalidOperationException($"{schema}: no required key tells the branches apart");
            }
            var test = string.Join(" || ", discriminators.Distinct().Select(k => $"Json.TryGet(e, \"{k}\", out _)"));
            b.Append($"    internal static {type} Read(JsonElement e)\n    {{\n        if (!({test}))\n        {{\n");
            b.Append($"            return new() {{ {inline.Name} = {inline.Read} }};\n        }}\n");
            b.Append($"        return new()\n        {{\n{Fields("            ")}        }};\n    }}\n}}\n");
        }
        else
        {
            b.Append($"    internal static {type} Read(JsonElement e) => new()\n    {{\n{Fields("        ")}    }};\n}}\n");
        }
    }

    static HashSet<string> Required(JsonElement s) =>
        s.TryGetProperty("required", out var r) ? r.EnumerateArray().Select(k => k.GetString()!).ToHashSet() : [];

    static Property ReadProperty(string schema, string key, JsonElement s, bool required, bool input, JsonElement schemas)
    {
        var path = $"{schema}.{key}";
        var name = Pascal(key, '_');
        var doc = PropertyDocs.TryGetValue(path, out var d) ? d : Doc(s);
        var nullable = !required;
        while (true)
        {
            if (s.TryGetProperty("oneOf", out var oneOf))
            {
                var branches = oneOf.EnumerateArray().Where(x => !(x.TryGetProperty("type", out var t) && t.GetString() == "null")).ToList();
                if (branches.Count != 1 || branches.Count == oneOf.GetArrayLength())
                {
                    throw new InvalidOperationException($"{path}: unsupported oneOf");
                }
                nullable = true;
                s = branches[0];
            }
            else if (s.TryGetProperty("$ref", out var r) && TypeOf(RefName(r.GetString()!)) is null)
            {
                s = schemas.GetProperty(RefName(r.GetString()!));
            }
            else
            {
                break;
            }
        }

        if (s.TryGetProperty("$ref", out var reference))
        {
            var t = TypeOf(RefName(reference.GetString()!))!;
            var read = $"Json.Object(e, \"{key}\", {t}.Read)";
            var write = $"w.WritePropertyName(\"{key}\");\n{name}.Write(w);";
            return nullable ? new(key, name, $"{t}?", true, read, write, doc) : new(key, name, t, false, $"{read} ?? new()", write, doc);
        }
        if (s.TryGetProperty("enum", out var values)
            && values.EnumerateArray().Select(v => v.GetString()).OrderBy(v => v).SequenceEqual(BackendValues.OrderBy(v => v)))
        {
            if (input)
            {
                throw new InvalidOperationException($"{path}: unsupported backend in an input");
            }
            var parse = $"Backends.Parse(Json.OptString(e, \"{key}\"))";
            return new(key, name, nullable ? "GGenBackend?" : "GGenBackend", nullable, nullable ? parse : $"{parse} ?? GGenBackend.Cpu", "", doc);
        }
        if (s.TryGetProperty("type", out var types) && types.ValueKind == JsonValueKind.Array
            && NonNullTypes(types).Count() < types.GetArrayLength())
        {
            nullable = true;
        }
        if (s.TryGetProperty("items", out var numbers) && numbers.TryGetProperty("type", out var nt) && nt.GetString() == "number")
        {
            var list = input ? "List<double>" : "IReadOnlyList<double>";
            return new(key, name, nullable ? $"{list}?" : list, nullable,
                $"Json.{(nullable ? "OptList" : "List")}(e, \"{key}\", x => x.GetDouble())",
                $"Json.List(w, \"{key}\", {name}, (w, x) => w.WriteNumberValue(x));", doc);
        }
        if (!input && s.TryGetProperty("items", out var rows) && rows.TryGetProperty("items", out var cells)
            && cells.TryGetProperty("type", out var ct) && ct.GetString() == "number")
        {
            var list = "IReadOnlyList<IReadOnlyList<double>>";
            return new(key, name, nullable ? $"{list}?" : list, nullable,
                $"Json.{(nullable ? "OptList" : "List")}(e, \"{key}\", x => x.EnumerateArray().Select(y => y.GetDouble()).ToList())", "", doc);
        }
        var field = Field(path, s);
        if (field.Item is not null)
        {
            var list = input ? $"List<{field.Item}>" : $"IReadOnlyList<{field.Item}>";
            return new(key, name, nullable ? $"{list}?" : list, nullable,
                $"Json.{(nullable ? "OptList" : "List")}(e, \"{key}\", {field.Item}.Read)",
                $"Json.List(w, \"{key}\", {name}, (w, x) => x.Write(w));", doc);
        }
        var value = field.Type == "string" || !nullable ? name : $"{name}.Value";
        if (key == "path" && field.Type == "string")
        {
            value = $"System.IO.Path.GetFullPath({value})";
        }
        return new(key, name, nullable ? $"{field.Type}?" : field.Type, nullable,
            $"Json.{(nullable ? "Opt" : "")}{field.Reader}(e, \"{key}\")",
            $"w.{field.Writer}(\"{key}\", {value});", doc);
    }

    static string? Doc(JsonElement s)
    {
        if (!s.TryGetProperty("description", out var d))
        {
            return null;
        }
        var text = d.GetString()!.Replace("&", "&amp;").Replace("<", "&lt;").Replace(">", "&gt;");
        return Regex.Replace(text, "`([^`]*)`", "<c>$1</c>");
    }

    static IEnumerable<JsonProperty> Sorted(JsonElement s) =>
        s.ValueKind == JsonValueKind.Object ? s.EnumerateObject().OrderBy(p => p.Name, StringComparer.Ordinal) : [];

    static string RefName(string r) => r[(r.LastIndexOf('/') + 1)..];

    static List<string> Words(string key, char sep)
    {
        if (key.Contains(sep))
        {
            return key.Split(sep).Select(w => w.ToLowerInvariant()).ToList();
        }
        var words = new List<StringBuilder> { new() };
        foreach (var c in key)
        {
            if (char.IsAsciiLetterUpper(c) && words[^1].Length > 0)
            {
                words.Add(new());
            }
            words[^1].Append(char.ToLowerInvariant(c));
        }
        return words.Select(w => w.ToString()).ToList();
    }

    static string Pascal(string key, char sep) => string.Concat(Words(key, sep).Select(w => char.ToUpperInvariant(w[0]) + w[1..]));

    static string Camel(string key)
    {
        var pascal = Pascal(key, '_');
        return char.ToLowerInvariant(pascal[0]) + pascal[1..];
    }
}
