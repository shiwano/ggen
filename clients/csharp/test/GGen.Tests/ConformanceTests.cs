using System.Collections.Concurrent;
using System.Security.Cryptography;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace GGen.Tests;

public class ConformanceTests
{
    [Fact]
    public async Task Cases()
    {
        using var file = JsonDocument.Parse(File.ReadAllBytes(Path.Combine(Support.Root, "tests/conformance/cases.json")));
        using var dirs = new Dirs();
        await using var ggen = await GGenSession.OpenAsync(dirs.Fake(), TestContext.Current.CancellationToken);
        var cases = file.RootElement.GetProperty("cases").EnumerateArray().ToLookup(c => c.TryGetProperty("cwd", out _));
        var failed = new List<string>();
        foreach (var c in cases[true])
        {
            var cwd = Directory.GetCurrentDirectory();
            Directory.SetCurrentDirectory(Path.Combine(Support.Root, "tests/conformance", c.GetProperty("cwd").GetString()!));
            try
            {
                var failures = await RunCase(ggen, c);
                if (failures.Count > 0)
                {
                    failed.Add($"{c.GetProperty("name").GetString()}: {string.Join("; ", failures)}");
                }
            }
            finally
            {
                Directory.SetCurrentDirectory(cwd);
            }
        }
        var runs = cases[false]
            .Select(async c =>
            {
                var failures = await RunCase(ggen, c);
                return failures.Count == 0 ? null : $"{c.GetProperty("name").GetString()}: {string.Join("; ", failures)}";
            })
            .ToList();
        failed.AddRange((await Task.WhenAll(runs)).OfType<string>());
        Assert.True(failed.Count == 0, string.Join("\n", failed));
    }

    private static JsonNode? ResolveMedia(JsonElement value) => value.ValueKind switch
    {
        JsonValueKind.Array => new JsonArray([.. value.EnumerateArray().Select(ResolveMedia)]),
        JsonValueKind.Object when value.TryGetProperty("$media", out var name) => JsonValue.Create(Support.Media(name.GetString()!)),
        JsonValueKind.Object when value.TryGetProperty("$relative", out var path) => JsonValue.Create(path.GetString()),
        JsonValueKind.Object when value.TryGetProperty("$nested", out var depth) => Enumerable.Range(1, depth.GetInt32() - 1).Aggregate(new JsonArray(), (inner, _) => new JsonArray(inner)),
        JsonValueKind.Object => new JsonObject(value.EnumerateObject().Select(p => KeyValuePair.Create(p.Name, ResolveMedia(p.Value)))),
        _ => JsonNode.Parse(value.GetRawText()),
    };

    private static JsonObject Object(JsonElement value) =>
        value.ValueKind == JsonValueKind.Object ? (JsonObject)JsonNode.Parse(value.GetRawText())! : [];

    private static async Task<List<string>> RunCase(GGenSession ggen, JsonElement c)
    {
        var progress = new ConcurrentQueue<GGenProgress>();
        var logged = new ConcurrentQueue<GGenLogRecord>();
        using var cancel = new CancellationTokenSource();
        var onCancel = c.TryGetProperty("cancel", out var cancelOn) && cancelOn.GetString() == "onProgress";
        var options = new GGenJobOptions
        {
            Progress = new Reporter<GGenProgress>(p =>
            {
                progress.Enqueue(p);
                if (onCancel && p.Fraction != null)
                {
                    cancel.Cancel();
                }
            }),
            Log = new Reporter<GGenLogRecord>(logged.Enqueue),
            Id = c.TryGetProperty("id", out var id) ? id.GetString() : null,
        };

        GGenRawResult? result = null;
        Exception? error = null;
        try
        {
            if (c.TryGetProperty("fetch", out var kind))
            {
                var fetch = new GGenFetchRequest(kind.GetString()!) { Verify = c.TryGetProperty("verify", out var verify) && verify.GetBoolean() };
                if (c.TryGetProperty("components", out var components))
                {
                    fetch.Components = components.EnumerateObject().ToDictionary(p => p.Name, p => GGenComponentWithLoras.Read(p.Value));
                }
                await ggen.FetchAsync(fetch, options, cancel.Token);
            }
            else
            {
                var raw = new GGenRawRequest(c.GetProperty("kind").GetString()!)
                {
                    Inputs = (JsonObject)ResolveMedia(c.GetProperty("inputs"))!,
                    Params = Object(Json(c, "params")),
                    Formats = Json(c, "formats").ValueKind == JsonValueKind.Object ? Object(Json(c, "formats")) : null,
                };
                result = await ggen.RunAsync(raw, options, cancel.Token);
            }
        }
        catch (Exception e)
        {
            error = e;
        }

        var expect = c.GetProperty("expect");
        var failures = new List<string>();
        if (Json(expect, "cancelled").ValueKind == JsonValueKind.True)
        {
            if (error is not OperationCanceledException)
            {
                failures.Add($"want a cancellation, got {error?.ToString() ?? "a result"}");
            }
            return failures;
        }
        if (error is OperationCanceledException)
        {
            return ["cancelled"];
        }
        if (expect.TryGetProperty("error", out var want))
        {
            if (error is not GGenException e)
            {
                return [$"want an error, got {error?.ToString() ?? "a result"}"];
            }
            if (want.GetProperty("code").GetString() != ErrorCodes.Name(e.Code))
            {
                return [$"code: want {want.GetProperty("code")}, got {e}"];
            }
            if (want.TryGetProperty("field", out var field) && field.GetString() != e.Field)
            {
                failures.Add($"field: want {field}, got {e.Field}");
            }
            if (want.TryGetProperty("message", out var message) && message.GetString() != e.Message)
            {
                failures.Add($"message: want {message}, got {e.Message}");
            }
            if (want.TryGetProperty("log", out var log) && log.ValueKind == JsonValueKind.True)
            {
                if (e.Log.Count == 0)
                {
                    failures.Add("log: empty");
                }
                if (!e.Log.SequenceEqual(logged))
                {
                    failures.Add($"log: {string.Join(", ", e.Log)}, notified {string.Join(", ", logged)}");
                }
            }
            return failures;
        }
        if (error != null)
        {
            return [error.ToString()];
        }
        if (result == null)
        {
            return failures;
        }
        if (expect.TryGetProperty("outputs", out var outputs))
        {
            var got = result.Outputs.Keys.ToList();
            var wanted = outputs.EnumerateObject().Select(p => p.Name).OrderBy(n => n, StringComparer.Ordinal).ToList();
            if (!got.SequenceEqual(wanted))
            {
                return [$"outputs: want {string.Join(",", wanted)}, got {string.Join(",", got)}"];
            }
            foreach (var p in outputs.EnumerateObject())
            {
                var output = result.Outputs[p.Name];
                Contains(failures, p.Name, View(output), p.Value);
                foreach (var file in Files(output))
                {
                    await CheckFile(failures, file);
                }
            }
        }
        if (expect.TryGetProperty("transcript", out var wantTranscript))
        {
            if (result.Outputs.GetValueOrDefault("transcript") is GGenTranscript transcript)
            {
                Contains(failures, "transcript", View(await transcript.ReadAsync()), wantTranscript);
            }
            else
            {
                failures.Add("transcript: type");
            }
        }
        if (expect.TryGetProperty("beats", out var wantBeats))
        {
            if (result.Outputs.GetValueOrDefault("beats") is GGenBeats beats)
            {
                Contains(failures, "beats", View(await beats.ReadAsync()), wantBeats);
            }
            else
            {
                failures.Add("beats: type");
            }
        }
        if (expect.TryGetProperty("intrinsics", out var wantIntrinsics))
        {
            if (result.Outputs.GetValueOrDefault("intrinsics") is GGenIntrinsics intrinsics)
            {
                Contains(failures, "intrinsics", View(await intrinsics.ReadAsync()), wantIntrinsics);
            }
            else
            {
                failures.Add("intrinsics: type");
            }
        }
        if (expect.TryGetProperty("embedding", out var wantEmbedding))
        {
            if (result.Outputs.GetValueOrDefault("embedding") is GGenEmbedding embedding)
            {
                Contains(failures, "embedding", View(await embedding.ReadAsync()), wantEmbedding);
            }
            else
            {
                failures.Add("embedding: type");
            }
        }
        if (expect.TryGetProperty("detections", out var wantDetections))
        {
            if (result.Outputs.GetValueOrDefault("detections") is GGenDetections detections)
            {
                Contains(failures, "detections", View(await detections.ReadAsync()), wantDetections);
            }
            else
            {
                failures.Add("detections: type");
            }
        }
        if (expect.TryGetProperty("shots", out var wantShots))
        {
            if (result.Outputs.GetValueOrDefault("shots") is GGenShots shots)
            {
                Contains(failures, "shots", View(await shots.ReadAsync()), wantShots);
            }
            else
            {
                failures.Add("shots: type");
            }
        }
        if (expect.TryGetProperty("tracks", out var wantTracks))
        {
            if (result.Outputs.GetValueOrDefault("tracks") is GGenTracks tracks)
            {
                Contains(failures, "tracks", View(await tracks.ReadAsync()), wantTracks);
            }
            else
            {
                failures.Add("tracks: type");
            }
        }
        if (expect.TryGetProperty("poses", out var wantPoses))
        {
            if (result.Outputs.GetValueOrDefault("poses") is GGenPoses poses)
            {
                Contains(failures, "poses", View(await poses.ReadAsync()), wantPoses);
            }
            else
            {
                failures.Add("poses: type");
            }
        }
        if (expect.TryGetProperty("faces", out var wantFaces))
        {
            if (result.Outputs.GetValueOrDefault("faces") is GGenFaces faces)
            {
                Contains(failures, "faces", View(await faces.ReadAsync()), wantFaces);
            }
            else
            {
                failures.Add("faces: type");
            }
        }
        if (expect.TryGetProperty("caption", out var wantCaption))
        {
            if (result.Outputs.GetValueOrDefault("caption") is GGenCaption caption)
            {
                Contains(failures, "caption", View(await caption.ReadAsync()), wantCaption);
            }
            else
            {
                failures.Add("caption: type");
            }
        }
        if (expect.TryGetProperty("classes", out var wantClasses))
        {
            if (result.Outputs.GetValueOrDefault("classes") is GGenClasses classes)
            {
                Contains(failures, "classes", View(await classes.ReadAsync()), wantClasses);
            }
            else
            {
                failures.Add("classes: type");
            }
        }
        if (expect.TryGetProperty("trajectories", out var wantTrajectories))
        {
            if (result.Outputs.GetValueOrDefault("trajectories") is GGenTrajectories trajectories)
            {
                Contains(failures, "trajectories", View(await trajectories.ReadAsync()), wantTrajectories);
            }
            else
            {
                failures.Add("trajectories: type");
            }
        }
        if (expect.TryGetProperty("cameras", out var wantCameras))
        {
            if (result.Outputs.GetValueOrDefault("cameras") is GGenCameras cameras)
            {
                Contains(failures, "cameras", View(await cameras.ReadAsync()), wantCameras);
            }
            else
            {
                failures.Add("cameras: type");
            }
        }
        if (expect.TryGetProperty("request", out var request))
        {
            Contains(failures, "request", result.Request, request);
        }
        if (expect.TryGetProperty("progress", out var wantProgress))
        {
            var matched = progress.Any(p =>
            {
                var view = new JsonObject
                {
                    ["status"] = p.Status,
                    ["queuePosition"] = p.QueuePosition,
                    ["fraction"] = p.Fraction,
                };
                var mismatches = new List<string>();
                Contains(mismatches, "progress", view, wantProgress);
                return mismatches.Count == 0;
            });
            if (!matched)
            {
                failures.Add($"no progress matches {wantProgress} in {string.Join(", ", progress)}");
            }
        }
        return failures;
    }

    private static JsonElement Json(JsonElement e, string key) => e.TryGetProperty(key, out var v) ? v : default;

    internal static JsonObject View(GGenOutput output) => output switch
    {
        GGenImage o => new() { ["type"] = "image", ["mediaType"] = o.MediaType, ["width"] = o.Width, ["height"] = o.Height },
        GGenAudio o => new() { ["type"] = "audio", ["mediaType"] = o.MediaType, ["sampleRate"] = o.SampleRate, ["channels"] = o.Channels },
        GGenVideo o => new()
        {
            ["type"] = "video",
            ["mediaType"] = o.MediaType,
            ["width"] = o.Width,
            ["height"] = o.Height,
            ["fps"] = o.Fps,
            ["count"] = o.Count,
            ["audio"] = o.Audio == null ? null : new JsonObject { ["sampleRate"] = o.Audio.SampleRate, ["channels"] = o.Audio.Channels },
        },
        GGenTranscript o => new() { ["type"] = "transcript", ["mediaType"] = o.MediaType },
        GGenBeats o => new() { ["type"] = "beats", ["mediaType"] = o.MediaType },
        GGenRaster o => new()
        {
            ["type"] = "raster",
            ["mediaType"] = o.MediaType,
            ["width"] = o.Width,
            ["height"] = o.Height,
            ["channels"] = o.Channels,
            ["dtype"] = o.Dtype,
            ["byteOrder"] = o.ByteOrder,
            ["layout"] = o.Layout,
            ["count"] = o.Count,
            ["fps"] = o.Fps,
        },
        GGenIntrinsics o => new() { ["type"] = "intrinsics", ["mediaType"] = o.MediaType },
        GGenEmbedding o => new() { ["type"] = "embedding", ["mediaType"] = o.MediaType },
        GGenDetections o => new() { ["type"] = "detections", ["mediaType"] = o.MediaType },
        GGenShots o => new() { ["type"] = "shots", ["mediaType"] = o.MediaType },
        GGenTracks o => new() { ["type"] = "tracks", ["mediaType"] = o.MediaType },
        GGenPoses o => new() { ["type"] = "poses", ["mediaType"] = o.MediaType },
        GGenFaces o => new() { ["type"] = "faces", ["mediaType"] = o.MediaType },
        GGenCaption o => new() { ["type"] = "caption", ["mediaType"] = o.MediaType },
        GGenClasses o => new() { ["type"] = "classes", ["mediaType"] = o.MediaType },
        GGenTrajectories o => new() { ["type"] = "trajectories", ["mediaType"] = o.MediaType },
        GGenCameras o => new() { ["type"] = "cameras", ["mediaType"] = o.MediaType },
        GGenImages o => new()
        {
            ["type"] = "images",
            ["mediaType"] = o.MediaType,
            ["count"] = o.Count,
            ["width"] = o.Width,
            ["height"] = o.Height,
            ["fps"] = o.Fps,
        },
        _ => [],
    };

    private static JsonObject View(GGenTranscriptContent t) => new()
    {
        ["text"] = t.Text,
        ["language"] = t.Language,
        ["spans"] = new JsonArray([.. t.Spans.Select(s => new JsonObject { ["text"] = s.Text, ["start"] = s.Start, ["end"] = s.End, ["speaker"] = s.Speaker })]),
    };

    private static JsonObject View(GGenBeatsContent b) => new()
    {
        ["beats"] = new JsonArray([.. b.Beats.Select(x => (JsonNode)x)]),
        ["downbeats"] = new JsonArray([.. b.Downbeats.Select(x => (JsonNode)x)]),
    };

    private static JsonObject View(GGenIntrinsicsContent i) => new()
    {
        ["matrix"] = new JsonArray([.. i.Matrix.Select(row => (JsonNode)new JsonArray([.. row.Select(x => (JsonNode)x)]))]),
    };

    private static JsonObject View(GGenEmbeddingContent e) => new()
    {
        ["vector"] = new JsonArray([.. e.Vector.Select(x => (JsonNode)x)]),
    };

    private static JsonObject View(GGenDetectionsContent d) => new()
    {
        ["detections"] = new JsonArray([.. d.Detections.Select(x => new JsonObject
        {
            ["box"] = new JsonObject { ["x0"] = x.Box.X0, ["y0"] = x.Box.Y0, ["x1"] = x.Box.X1, ["y1"] = x.Box.Y1 },
            ["label"] = x.Label,
            ["score"] = x.Score,
        })]),
    };

    private static JsonObject View(GGenShotsContent s) => new()
    {
        ["fps"] = s.Fps,
        ["shots"] = new JsonArray([.. s.Shots.Select(x => new JsonObject { ["start"] = x.Start, ["end"] = x.End })]),
    };

    private static JsonObject View(GGenTracksContent t) => new()
    {
        ["fps"] = t.Fps,
        ["tracks"] = new JsonArray([.. t.Tracks.Select(x => new JsonObject
        {
            ["id"] = x.Id,
            ["label"] = x.Label,
            ["boxes"] = new JsonArray([.. x.Boxes.Select(b => new JsonObject
            {
                ["frame"] = b.Frame,
                ["score"] = b.Score,
                ["box"] = new JsonObject { ["x0"] = b.Box.X0, ["y0"] = b.Box.Y0, ["x1"] = b.Box.X1, ["y1"] = b.Box.Y1 },
            })]),
        })]),
    };

    private static JsonObject View(GGenPosesContent content) => new()
    {
        ["poses"] = new JsonArray([.. content.Poses.Select(a => new JsonObject
        {
            ["keypoints"] = new JsonArray([.. a.Keypoints.Select(b => new JsonObject { ["x"] = b.X, ["y"] = b.Y, ["score"] = b.Score })]),
        })]),
    };

    private static JsonObject View(GGenFacesContent content) => new()
    {
        ["faces"] = new JsonArray([.. content.Faces.Select(a => new JsonObject
        {
            ["box"] = new JsonObject { ["x0"] = a.Box.X0, ["y0"] = a.Box.Y0, ["x1"] = a.Box.X1, ["y1"] = a.Box.Y1 },
            ["landmarks"] = new JsonArray([.. a.Landmarks.Select(b => new JsonObject { ["x"] = b.X, ["y"] = b.Y })]),
            ["score"] = a.Score,
        })]),
    };

    private static JsonObject View(GGenCaptionContent content) => new()
    {
        ["text"] = content.Text,
    };

    private static JsonObject View(GGenClassesContent content) => new()
    {
        ["classes"] = new JsonArray([.. content.Classes.Select(a => new JsonObject { ["label"] = a.Label, ["score"] = a.Score })]),
    };

    private static JsonObject View(GGenTrajectoriesContent content) => new()
    {
        ["fps"] = content.Fps,
        ["trajectories"] = new JsonArray([.. content.Trajectories.Select(a => new JsonObject
        {
            ["positions"] = new JsonArray([.. a.Positions.Select(b => new JsonObject { ["x"] = b.X, ["y"] = b.Y, ["visible"] = b.Visible })]),
        })]),
    };

    private static JsonObject View(GGenCamerasContent content) => new()
    {
        ["fps"] = content.Fps,
        ["cameras"] = new JsonArray([.. content.Cameras.Select(a => new JsonObject
        {
            ["intrinsics"] = new JsonArray([.. a.Intrinsics.Select(r => new JsonArray([.. r.Select(v => JsonValue.Create(v))]))]),
            ["extrinsics"] = new JsonArray([.. a.Extrinsics.Select(r => new JsonArray([.. r.Select(v => JsonValue.Create(v))]))]),
        })]),
    };

    private static IEnumerable<GGenFile> Files(GGenOutput output) => output switch
    {
        GGenImages images => images.Items,
        GGenFile file => [file],
        _ => [],
    };

    private static async Task CheckFile(List<string> failures, GGenFile file)
    {
        byte[] data;
        try
        {
            data = await file.ReadAllBytesAsync();
        }
        catch (IOException e)
        {
            failures.Add($"{file.Name}: {e.Message}");
            return;
        }
        if (data.Length != file.Size)
        {
            failures.Add($"{file.Name}: size {data.Length}, want {file.Size}");
        }
        if (Convert.ToHexStringLower(SHA256.HashData(data)) != file.Sha256)
        {
            failures.Add($"{file.Name}: sha256 mismatch");
        }
    }

    private static double? Number(JsonNode? node) =>
        node is JsonValue v && v.GetValueKind() == JsonValueKind.Number
            ? double.Parse(v.ToJsonString(), System.Globalization.CultureInfo.InvariantCulture)
            : null;

    /// <summary>Whether <paramref name="actual"/> equals <paramref name="expected"/>, numbers by value.</summary>
    private static bool Same(JsonNode? actual, JsonElement expected)
    {
        if (expected.ValueKind == JsonValueKind.Number)
        {
            return Number(actual) == expected.GetDouble();
        }
        if (expected.ValueKind == JsonValueKind.Null)
        {
            return actual == null;
        }
        return actual != null && JsonNode.DeepEquals(actual, JsonNode.Parse(expected.GetRawText()));
    }

    /// <summary>Checks that <paramref name="actual"/> holds the expected values; <c>{"$type": "integer"}</c> matches any integer, <c>{"$type": "number"}</c> any number.</summary>
    private static void Contains(List<string> failures, string path, JsonNode? actual, JsonElement expected)
    {
        if (expected.ValueKind != JsonValueKind.Object)
        {
            if (!Same(actual, expected))
            {
                failures.Add($"{path}: want {expected}, got {actual?.ToJsonString() ?? "null"}");
            }
            return;
        }
        if (expected.TryGetProperty("$type", out var type) && type.GetString() == "integer")
        {
            if (Number(actual) is not { } n || n % 1 != 0)
            {
                failures.Add($"{path}: want an integer, got {actual?.ToJsonString() ?? "null"}");
            }
            return;
        }
        if (expected.TryGetProperty("$type", out type) && type.GetString() == "number")
        {
            if (Number(actual) == null)
            {
                failures.Add($"{path}: want a number, got {actual?.ToJsonString() ?? "null"}");
            }
            return;
        }
        if (actual is not JsonObject obj)
        {
            failures.Add($"{path}: want an object, got {actual?.ToJsonString() ?? "null"}");
            return;
        }
        foreach (var p in expected.EnumerateObject())
        {
            Contains(failures, $"{path}.{p.Name}", obj[p.Name], p.Value);
        }
    }
}
