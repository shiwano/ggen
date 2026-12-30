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

/// <summary>An output of a job: a <see cref="GGenFile"/> or <see cref="GGenImages"/>.</summary>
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
        var type = Json.String(e, "type");
        return OutputTypes.Read(type, e, moves)
            ?? throw new GGenException(GGenErrorCode.Internal, $"output {Json.String(e, "name")} of unknown type \"{type}\"");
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

    private protected async Task<T> ReadJsonAsync<T>(Func<JsonElement, T> read, CancellationToken cancellationToken)
    {
        using var stream = OpenRead();
        using var doc = await JsonDocument.ParseAsync(stream, cancellationToken: cancellationToken).ConfigureAwait(false);
        return read(doc.RootElement);
    }

    internal sealed record Source(string Name, string MediaType, long Size, string Sha256, string Origin, Moves Moves)
    {
        public static Source Read(JsonElement e, Moves moves) =>
            new(Json.String(e, "name"), Json.String(e, "mediaType"), Json.Long(e, "size"), Json.String(e, "sha256"), Json.String(e, "file"), moves);
    }
}

/// <summary>A sequence of images, such as the frames of a video.</summary>
public sealed class GGenImages : GGenOutput
{
    private GGenImages(string name, string mediaType)
        : base(name, mediaType)
    {
    }

    internal static new GGenImages Read(JsonElement e, Moves moves)
    {
        var name = Json.String(e, "name");
        var mediaType = Json.String(e, "mediaType");
        var width = Json.Int(e, "width");
        var height = Json.Int(e, "height");
        var index = 0;
        return new(name, mediaType)
        {
            Count = Json.Int(e, "count"),
            Width = width,
            Height = height,
            Fps = Json.OptDouble(e, "fps"),
            Items = Json.List(e, "items", item => item.ValueKind == JsonValueKind.Object
                ? new GGenImage(GGenFile.Source.Read(item, moves) with { Name = $"{name}/{index++}", MediaType = mediaType }) { Width = width, Height = height }
                : throw new GGenException(GGenErrorCode.Internal, $"an unreadable event: an item of output {name} is not an object")),
        };
    }

    public int Count { get; private init; }

    public int Width { get; private init; }

    public int Height { get; private init; }

    /// <summary>Set for the frames of a video.</summary>
    public double? Fps { get; private init; }

    public IReadOnlyList<GGenImage> Items { get; private init; } = [];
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
