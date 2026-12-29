using System.Text.Json;
using System.Text.Json.Nodes;

namespace GGen;

/// <summary>The outputs of a job by name, and the request as run.</summary>
public sealed class GGenRawResult
{
    internal GGenRawResult(IReadOnlyDictionary<string, GGenOutput> outputs, JsonElement request)
    {
        Outputs = outputs;
        RequestElement = request;
    }

    public IReadOnlyDictionary<string, GGenOutput> Outputs { get; }

    /// <summary>The request as run, with defaults and the seed filled in.</summary>
    public JsonObject Request => JsonNode.Parse(RequestElement.GetRawText()) as JsonObject ?? [];

    internal JsonElement RequestElement { get; }

    internal T? TakeOptional<T>(string name)
        where T : GGenOutput
    {
        if (!Outputs.TryGetValue(name, out var output))
        {
            return null;
        }
        return output as T ?? throw new GGenException(GGenErrorCode.Internal, $"output {name} has an unexpected type");
    }

    internal T Take<T>(string name)
        where T : GGenOutput =>
        TakeOptional<T>(name) ?? throw new GGenException(GGenErrorCode.Internal, $"the result lacks output {name}");
}

/// <summary>An output of a job: <see cref="GGenImage"/>, <see cref="GGenImages"/>, <see cref="GGenAudio"/>, <see cref="GGenVideo"/>, <see cref="GGenTranscript"/>, <see cref="GGenBeats"/>, <see cref="GGenRaster"/>, <see cref="GGenIntrinsics"/>, <see cref="GGenEmbedding"/>, <see cref="GGenDetections"/>, <see cref="GGenShots"/>, <see cref="GGenTracks"/>, <see cref="GGenPoses"/>, <see cref="GGenFaces"/>, <see cref="GGenCaption"/>, <see cref="GGenClasses"/>, <see cref="GGenTrajectories"/> or <see cref="GGenCameras"/>.</summary>
public abstract class GGenOutput
{
    private protected GGenOutput(string name, string mediaType)
    {
        Name = name;
        MediaType = mediaType;
    }

    public string Name { get; }

    public string MediaType { get; }

    internal static GGenOutput Read(JsonElement e, Moves moves)
    {
        var name = Json.String(e, "name");
        var mediaType = Json.String(e, "mediaType");
        var type = Json.String(e, "type");
        GGenFile.Source File() => new(name, mediaType, Json.Long(e, "size"), Json.String(e, "sha256"), Json.String(e, "file"), moves);
        return type switch
        {
            "image" => new GGenImage(File(), Json.Int(e, "width"), Json.Int(e, "height")),
            "audio" => new GGenAudio(File(), Json.Int(e, "sampleRate"), Json.Int(e, "channels")),
            "video" => new GGenVideo(
                File(),
                Json.Int(e, "width"),
                Json.Int(e, "height"),
                Json.Double(e, "fps"),
                Json.Int(e, "count"),
                Json.Object(e, "audio", a => new GGenAudioTrack(Json.Int(a, "sampleRate"), Json.Int(a, "channels")))),
            "images" => ReadImages(e, name, mediaType, moves),
            "transcript" => new GGenTranscript(File()),
            "beats" => new GGenBeats(File()),
            "raster" => new GGenRaster(
                File(),
                Json.Int(e, "width"),
                Json.Int(e, "height"),
                Json.Int(e, "channels"),
                Json.String(e, "dtype"),
                Json.String(e, "byteOrder"),
                Json.String(e, "layout"),
                Json.OptInt(e, "count"),
                Json.OptDouble(e, "fps")),
            "intrinsics" => new GGenIntrinsics(File()),
            "embedding" => new GGenEmbedding(File()),
            "detections" => new GGenDetections(File()),
            "shots" => new GGenShots(File()),
            "tracks" => new GGenTracks(File()),
            "poses" => new GGenPoses(File()),
            "faces" => new GGenFaces(File()),
            "caption" => new GGenCaption(File()),
            "classes" => new GGenClasses(File()),
            "trajectories" => new GGenTrajectories(File()),
            "cameras" => new GGenCameras(File()),
            _ => throw new GGenException(GGenErrorCode.Internal, $"output {name} of unknown type \"{type}\""),
        };
    }

    private static GGenImages ReadImages(JsonElement e, string name, string mediaType, Moves moves)
    {
        var width = Json.Int(e, "width");
        var height = Json.Int(e, "height");
        var index = 0;
        var items = Json.List(e, "items", item => new GGenImage(
            new GGenFile.Source($"{name}/{index++}", mediaType, Json.Long(item, "size"), Json.String(item, "sha256"), Json.String(item, "file"), moves),
            width,
            height));
        return new GGenImages(name, mediaType, Json.Int(e, "count"), width, height, Json.OptDouble(e, "fps"), items);
    }
}

/// <summary>An output file. It is removed after <see cref="GGenOptions.OutputTtl"/> or when the session closes unless saved.</summary>
public abstract class GGenFile : GGenOutput
{
    private readonly string _origin;
    private readonly Moves _moves;

    private protected GGenFile(Source source)
        : base(source.Name, source.MediaType)
    {
        Size = source.Size;
        Sha256 = source.Sha256;
        _origin = source.Origin;
        _moves = source.Moves;
    }

    public long Size { get; }

    public string Sha256 { get; }

    /// <summary>
    /// The absolute path of the file. It throws an <see cref="IOException"/> once another output was
    /// saved over it.
    /// </summary>
    public string Path => _moves.PathOf(_origin, Name);

    public Task<byte[]> ReadAllBytesAsync(CancellationToken cancellationToken = default) =>
        File.ReadAllBytesAsync(Path, cancellationToken);

    /// <summary>Opens the file for reading.</summary>
    public FileStream OpenRead() => new(Path, FileMode.Open, FileAccess.Read, FileShare.Read, 4096, useAsync: true);

    /// <summary>
    /// Moves the file to <paramref name="path"/>, copying it across file systems. <see cref="Path"/>
    /// returns the new path afterwards, also in the result of a resubmitted job.
    /// </summary>
    public Task SaveAsync(string path, CancellationToken cancellationToken = default)
    {
        var target = System.IO.Path.GetFullPath(path);
        return Task.Run(() => _moves.Save(_origin, Name, target), cancellationToken);
    }

    internal sealed record Source(string Name, string MediaType, long Size, string Sha256, string Origin, Moves Moves);
}

/// <summary>A PNG image.</summary>
public sealed class GGenImage : GGenFile
{
    internal GGenImage(Source source, int width, int height)
        : base(source)
    {
        Width = width;
        Height = height;
    }

    public int Width { get; }

    public int Height { get; }
}

/// <summary>A WAV or Ogg Vorbis file.</summary>
public sealed class GGenAudio : GGenFile
{
    internal GGenAudio(Source source, int sampleRate, int channels)
        : base(source)
    {
        SampleRate = sampleRate;
        Channels = channels;
    }

    public int SampleRate { get; }

    public int Channels { get; }
}

/// <summary>The audio track of a <see cref="GGenVideo"/>.</summary>
public sealed record GGenAudioTrack(int SampleRate, int Channels);

/// <summary>A WebM file of <see cref="Count"/> frames.</summary>
public sealed class GGenVideo : GGenFile
{
    internal GGenVideo(Source source, int width, int height, double fps, int count, GGenAudioTrack? audio)
        : base(source)
    {
        Width = width;
        Height = height;
        Fps = fps;
        Count = count;
        Audio = audio;
    }

    public int Width { get; }

    public int Height { get; }

    public double Fps { get; }

    public int Count { get; }

    /// <summary>The audio track, if any.</summary>
    public GGenAudioTrack? Audio { get; }
}

/// <summary>A <see cref="GGenTranscriptContent"/> as a JSON file.</summary>
public sealed class GGenTranscript : GGenFile
{
    internal GGenTranscript(Source source)
        : base(source)
    {
    }

    /// <summary>Reads and parses the file.</summary>
    public async Task<GGenTranscriptContent> ReadAsync(CancellationToken cancellationToken = default)
    {
        using var stream = OpenRead();
        using var doc = await JsonDocument.ParseAsync(stream, cancellationToken: cancellationToken).ConfigureAwait(false);
        return GGenTranscriptContent.Read(doc.RootElement);
    }
}

/// <summary>A <see cref="GGenBeatsContent"/> as a JSON file.</summary>
public sealed class GGenBeats : GGenFile
{
    internal GGenBeats(Source source)
        : base(source)
    {
    }

    /// <summary>Reads and parses the file.</summary>
    public async Task<GGenBeatsContent> ReadAsync(CancellationToken cancellationToken = default)
    {
        using var stream = OpenRead();
        using var doc = await JsonDocument.ParseAsync(stream, cancellationToken: cancellationToken).ConfigureAwait(false);
        return GGenBeatsContent.Read(doc.RootElement);
    }
}

/// <summary>Float32 values without a header, <see cref="Channels"/> per pixel, row by row from the top left; for video, frame after frame.</summary>
public sealed class GGenRaster : GGenFile
{
    internal GGenRaster(Source source, int width, int height, int channels, string dtype, string byteOrder, string layout, int? count, double? fps)
        : base(source)
    {
        Width = width;
        Height = height;
        Channels = channels;
        Dtype = dtype;
        ByteOrder = byteOrder;
        Layout = layout;
        Count = count;
        Fps = fps;
    }

    public int Width { get; }

    public int Height { get; }

    public int Channels { get; }

    /// <summary><c>float32</c>.</summary>
    public string Dtype { get; }

    /// <summary><c>little</c>.</summary>
    public string ByteOrder { get; }

    /// <summary><c>hwc</c>.</summary>
    public string Layout { get; }

    /// <summary>The number of frames, for video.</summary>
    public int? Count { get; }

    /// <summary>The frame rate, for video.</summary>
    public double? Fps { get; }
}

/// <summary>A <see cref="GGenIntrinsicsContent"/> as a JSON file.</summary>
public sealed class GGenIntrinsics : GGenFile
{
    internal GGenIntrinsics(Source source)
        : base(source)
    {
    }

    /// <summary>Reads and parses the file.</summary>
    public async Task<GGenIntrinsicsContent> ReadAsync(CancellationToken cancellationToken = default)
    {
        using var stream = OpenRead();
        using var doc = await JsonDocument.ParseAsync(stream, cancellationToken: cancellationToken).ConfigureAwait(false);
        return GGenIntrinsicsContent.Read(doc.RootElement);
    }
}

/// <summary>A <see cref="GGenEmbeddingContent"/> as a JSON file.</summary>
public sealed class GGenEmbedding : GGenFile
{
    internal GGenEmbedding(Source source)
        : base(source)
    {
    }

    /// <summary>Reads and parses the file.</summary>
    public async Task<GGenEmbeddingContent> ReadAsync(CancellationToken cancellationToken = default)
    {
        using var stream = OpenRead();
        using var doc = await JsonDocument.ParseAsync(stream, cancellationToken: cancellationToken).ConfigureAwait(false);
        return GGenEmbeddingContent.Read(doc.RootElement);
    }
}

/// <summary>A <see cref="GGenDetectionsContent"/> as a JSON file.</summary>
public sealed class GGenDetections : GGenFile
{
    internal GGenDetections(Source source)
        : base(source)
    {
    }

    /// <summary>Reads and parses the file.</summary>
    public async Task<GGenDetectionsContent> ReadAsync(CancellationToken cancellationToken = default)
    {
        using var stream = OpenRead();
        using var doc = await JsonDocument.ParseAsync(stream, cancellationToken: cancellationToken).ConfigureAwait(false);
        return GGenDetectionsContent.Read(doc.RootElement);
    }
}

/// <summary>A <see cref="GGenShotsContent"/> as a JSON file.</summary>
public sealed class GGenShots : GGenFile
{
    internal GGenShots(Source source)
        : base(source)
    {
    }

    /// <summary>Reads and parses the file.</summary>
    public async Task<GGenShotsContent> ReadAsync(CancellationToken cancellationToken = default)
    {
        using var stream = OpenRead();
        using var doc = await JsonDocument.ParseAsync(stream, cancellationToken: cancellationToken).ConfigureAwait(false);
        return GGenShotsContent.Read(doc.RootElement);
    }
}

/// <summary>A <see cref="GGenTracksContent"/> as a JSON file.</summary>
public sealed class GGenTracks : GGenFile
{
    internal GGenTracks(Source source)
        : base(source)
    {
    }

    /// <summary>Reads and parses the file.</summary>
    public async Task<GGenTracksContent> ReadAsync(CancellationToken cancellationToken = default)
    {
        using var stream = OpenRead();
        using var doc = await JsonDocument.ParseAsync(stream, cancellationToken: cancellationToken).ConfigureAwait(false);
        return GGenTracksContent.Read(doc.RootElement);
    }
}

/// <summary>A <see cref="GGenPosesContent"/> as a JSON file.</summary>
public sealed class GGenPoses : GGenFile
{
    internal GGenPoses(Source source)
        : base(source)
    {
    }

    /// <summary>Reads and parses the file.</summary>
    public async Task<GGenPosesContent> ReadAsync(CancellationToken cancellationToken = default)
    {
        using var stream = OpenRead();
        using var doc = await JsonDocument.ParseAsync(stream, cancellationToken: cancellationToken).ConfigureAwait(false);
        return GGenPosesContent.Read(doc.RootElement);
    }
}

/// <summary>A <see cref="GGenFacesContent"/> as a JSON file.</summary>
public sealed class GGenFaces : GGenFile
{
    internal GGenFaces(Source source)
        : base(source)
    {
    }

    /// <summary>Reads and parses the file.</summary>
    public async Task<GGenFacesContent> ReadAsync(CancellationToken cancellationToken = default)
    {
        using var stream = OpenRead();
        using var doc = await JsonDocument.ParseAsync(stream, cancellationToken: cancellationToken).ConfigureAwait(false);
        return GGenFacesContent.Read(doc.RootElement);
    }
}

/// <summary>A <see cref="GGenCaptionContent"/> as a JSON file.</summary>
public sealed class GGenCaption : GGenFile
{
    internal GGenCaption(Source source)
        : base(source)
    {
    }

    /// <summary>Reads and parses the file.</summary>
    public async Task<GGenCaptionContent> ReadAsync(CancellationToken cancellationToken = default)
    {
        using var stream = OpenRead();
        using var doc = await JsonDocument.ParseAsync(stream, cancellationToken: cancellationToken).ConfigureAwait(false);
        return GGenCaptionContent.Read(doc.RootElement);
    }
}

/// <summary>A <see cref="GGenClassesContent"/> as a JSON file.</summary>
public sealed class GGenClasses : GGenFile
{
    internal GGenClasses(Source source)
        : base(source)
    {
    }

    /// <summary>Reads and parses the file.</summary>
    public async Task<GGenClassesContent> ReadAsync(CancellationToken cancellationToken = default)
    {
        using var stream = OpenRead();
        using var doc = await JsonDocument.ParseAsync(stream, cancellationToken: cancellationToken).ConfigureAwait(false);
        return GGenClassesContent.Read(doc.RootElement);
    }
}

/// <summary>A <see cref="GGenTrajectoriesContent"/> as a JSON file.</summary>
public sealed class GGenTrajectories : GGenFile
{
    internal GGenTrajectories(Source source)
        : base(source)
    {
    }

    /// <summary>Reads and parses the file.</summary>
    public async Task<GGenTrajectoriesContent> ReadAsync(CancellationToken cancellationToken = default)
    {
        using var stream = OpenRead();
        using var doc = await JsonDocument.ParseAsync(stream, cancellationToken: cancellationToken).ConfigureAwait(false);
        return GGenTrajectoriesContent.Read(doc.RootElement);
    }
}

/// <summary>A <see cref="GGenCamerasContent"/> as a JSON file.</summary>
public sealed class GGenCameras : GGenFile
{
    internal GGenCameras(Source source)
        : base(source)
    {
    }

    /// <summary>Reads and parses the file.</summary>
    public async Task<GGenCamerasContent> ReadAsync(CancellationToken cancellationToken = default)
    {
        using var stream = OpenRead();
        using var doc = await JsonDocument.ParseAsync(stream, cancellationToken: cancellationToken).ConfigureAwait(false);
        return GGenCamerasContent.Read(doc.RootElement);
    }
}

/// <summary>A sequence of images, such as the frames of a video.</summary>
public sealed class GGenImages : GGenOutput
{
    internal GGenImages(string name, string mediaType, int count, int width, int height, double? fps, IReadOnlyList<GGenImage> items)
        : base(name, mediaType)
    {
        Count = count;
        Width = width;
        Height = height;
        Fps = fps;
        Items = items;
    }

    public int Count { get; }

    public int Width { get; }

    public int Height { get; }

    /// <summary>Set for the frames of a video.</summary>
    public double? Fps { get; }

    public IReadOnlyList<GGenImage> Items { get; }
}

/// <summary>
/// Where <see cref="GGenFile.SaveAsync"/> moved each session file, which file each saved path
/// holds, and the size and modification time the file had there.
/// </summary>
internal sealed class Moves
{
    private static readonly StringComparer Paths = Os.IsWindows ? StringComparer.OrdinalIgnoreCase : StringComparer.Ordinal;

    private readonly object _gate = new();
    private readonly object _saving = new();
    private readonly Dictionary<string, (string Target, FileId Id)> _targets = new(Paths);
    private readonly Dictionary<string, string> _owners = new(Paths);

    private readonly record struct FileId(long Length, long Modified);

    private static FileId? Identity(string path)
    {
        var info = new FileInfo(path);
        return info.Exists ? new FileId(info.Length, info.LastWriteTimeUtc.Ticks) : null;
    }

    public string PathOf(string origin, string name)
    {
        string target;
        FileId id;
        lock (_gate)
        {
            if (!_targets.TryGetValue(origin, out var moved))
            {
                return origin;
            }
            (target, id) = moved;
            if (!_owners.TryGetValue(target, out var owner) || !Paths.Equals(owner, origin))
            {
                throw Overwritten(target, name);
            }
        }
        if (Identity(target) is { } now && now != id)
        {
            throw Overwritten(target, name);
        }
        return target;
    }

    private static void TryDelete(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
        }
    }

    private static IOException Overwritten(string target, string name) => new($"{target} no longer holds {name}; it was overwritten");

    public void Save(string origin, string name, string target)
    {
        lock (_saving)
        {
            var source = PathOf(origin, name);
            if (Paths.Equals(source, target))
            {
                return;
            }
            var dir = System.IO.Path.GetDirectoryName(target)!;
            Directory.CreateDirectory(dir);
            var temp = System.IO.Path.Combine(dir, $".{System.IO.Path.GetFileName(target)}.{Guid.NewGuid():N}.tmp");
            try
            {
                File.Move(source, temp);
            }
            catch
            {
                if (File.Exists(source))
                {
                    TryDelete(temp);
                }
                throw;
            }
            try
            {
#if NET5_0_OR_GREATER
                File.Move(temp, target, overwrite: true);
#else
                if (File.Exists(target))
                {
                    File.Replace(temp, target, null);
                }
                else
                {
                    File.Move(temp, target);
                }
#endif
            }
            catch
            {
                try
                {
                    File.Move(temp, source);
                }
                catch (Exception e) when (e is IOException or UnauthorizedAccessException)
                {
                }
                throw;
            }
            var id = Identity(target) ?? throw new FileNotFoundException($"{target} vanished after the move", target);
            lock (_gate)
            {
                _targets[origin] = (target, id);
                _owners[target] = origin;
            }
        }
    }
}
