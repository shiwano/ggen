using System.Text.Json;

namespace GGen;

/// <summary>
/// An input file: <see cref="Path"/> in a request. The request of a result has <see cref="Upload"/>,
/// the uploaded content the session ran with, in its place.
/// </summary>
public sealed record GGenMedia
{
    public GGenMedia()
    {
    }

    public GGenMedia(string path) => Path = path;

    public string? Path { get; set; }

    public string? Upload { get; set; }

    public static implicit operator GGenMedia(string path) => new(path);

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        WriteFields(w, Path, Upload);
        w.WriteEndObject();
    }

    internal static void WriteFields(Utf8JsonWriter w, string? path, string? upload)
    {
        if (path != null)
        {
            w.WriteString("path", System.IO.Path.GetFullPath(path));
        }
        if (upload != null)
        {
            w.WriteString("upload", upload);
        }
    }

    internal static GGenMedia Read(JsonElement e) => new() { Path = Json.OptString(e, "path"), Upload = Json.OptString(e, "upload") };
}

/// <summary>An input file placed at a frame.</summary>
public sealed record GGenGuideMedia
{
    public GGenGuideMedia()
    {
    }

    public GGenGuideMedia(string path, int frame)
    {
        Path = path;
        Frame = frame;
    }

    public string? Path { get; set; }

    public string? Upload { get; set; }

    public int Frame { get; set; }

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        GGenMedia.WriteFields(w, Path, Upload);
        w.WriteNumber("frame", Frame);
        w.WriteEndObject();
    }

    internal static GGenGuideMedia Read(JsonElement e) =>
        new() { Path = Json.OptString(e, "path"), Upload = Json.OptString(e, "upload"), Frame = Json.Int(e, "frame") };
}

/// <summary>
/// A WebM file (<see cref="File"/>), or <see cref="Frames"/> with their frame rate and an optional
/// audio track.
/// </summary>
public sealed record GGenVideoInput
{
    public GGenMedia? File { get; set; }

    public List<GGenMedia>? Frames { get; set; }

    public double Fps { get; set; }

    public GGenMedia? Audio { get; set; }

    public static GGenVideoInput FromFrames(IEnumerable<GGenMedia> frames, double fps, GGenMedia? audio = null) =>
        new() { Frames = [.. frames], Fps = fps, Audio = audio };

    public static implicit operator GGenVideoInput(string path) => new() { File = path };

    public static implicit operator GGenVideoInput(GGenMedia file) => new() { File = file };

    internal void Write(Utf8JsonWriter w)
    {
        if (Frames == null)
        {
            (File ?? new GGenMedia()).Write(w);
            return;
        }
        w.WriteStartObject();
        Json.List(w, "frames", Frames, (w, f) => f.Write(w));
        w.WriteNumber("fps", Fps);
        if (Audio != null)
        {
            w.WritePropertyName("audio");
            Audio.Write(w);
        }
        w.WriteEndObject();
    }

    internal static GGenVideoInput Read(JsonElement e) =>
        Json.TryGet(e, "frames", out _)
            ? new() { Frames = Json.List(e, "frames", GGenMedia.Read), Fps = Json.Double(e, "fps"), Audio = Json.Object(e, "audio", GGenMedia.Read) }
            : new() { File = GGenMedia.Read(e) };
}

public enum GGenAudioFormat
{
    Wav,
    Ogg,
}

/// <summary>A video output format.</summary>
public enum GGenVideoFormat
{
    Webm,
}

/// <summary>An image output format.</summary>
public enum GGenImageFormat
{
    Png,
}

internal static class Formats
{
    public static string Name(GGenAudioFormat format) => format == GGenAudioFormat.Ogg ? "ogg" : "wav";

    public static string Name(GGenVideoFormat format) => "webm";

    public static string Name(GGenImageFormat format) => "png";

    public static GGenAudioFormat? Audio(string? name) => name switch
    {
        "wav" => GGenAudioFormat.Wav,
        "ogg" => GGenAudioFormat.Ogg,
        _ => null,
    };

    public static GGenVideoFormat? Video(string? name) => name switch
    {
        "webm" => GGenVideoFormat.Webm,
        _ => null,
    };

    public static GGenImageFormat? Image(string? name) => name switch
    {
        "png" => GGenImageFormat.Png,
        _ => null,
    };
}

/// <summary>The output formats of an audio operation. <c>null</c> is WAV.</summary>
public sealed record GGenAudioFormats
{
    public GGenAudioFormat? Audio { get; set; }

    internal bool IsDefault => Audio == null;

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        if (Audio is { } audio)
        {
            w.WriteString("audio", Formats.Name(audio));
        }
        w.WriteEndObject();
    }

    internal static GGenAudioFormats Read(JsonElement e) => new() { Audio = Formats.Audio(Json.OptString(e, "audio")) };
}

/// <summary>The output formats of an image operation. <c>null</c> is PNG.</summary>
public sealed record GGenImageFormats
{
    public GGenImageFormat? Image { get; set; }

    internal bool IsDefault => Image == null;

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        if (Image is { } image)
        {
            w.WriteString("image", Formats.Name(image));
        }
        w.WriteEndObject();
    }

    internal static GGenImageFormats Read(JsonElement e) => new() { Image = Formats.Image(Json.OptString(e, "image")) };
}

/// <summary>
/// The output formats of a video operation: at most one of <see cref="Video"/>, <see cref="Images"/>,
/// <see cref="Image"/> and <see cref="Audio"/>, which names the output; none is a WebM <c>video</c>.
/// </summary>
public sealed record GGenVideoFormats
{
    /// <summary>The video with its audio, as <c>video</c>.</summary>
    public GGenVideoFormat? Video { get; set; }

    /// <summary>The frames, as <c>frames</c>.</summary>
    public GGenImageFormat? Images { get; set; }

    /// <summary>The frame <see cref="Frame"/> alone, as <c>image</c>.</summary>
    public GGenImageFormat? Image { get; set; }

    /// <summary>The 0-based frame to return with <see cref="Image"/>, which requires it.</summary>
    public int? Frame { get; set; }

    /// <summary>The audio alone, as <c>audio</c>.</summary>
    public GGenAudioFormat? Audio { get; set; }

    internal bool IsDefault => Video == null && Images == null && Image == null && Frame == null && Audio == null;

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        if (Video is { } video)
        {
            w.WriteString("video", Formats.Name(video));
        }
        if (Images is { } images)
        {
            w.WriteString("images", Formats.Name(images));
        }
        if (Image is { } image)
        {
            w.WriteString("image", Formats.Name(image));
        }
        if (Frame is { } frame)
        {
            w.WriteNumber("frame", frame);
        }
        if (Audio is { } audio)
        {
            w.WriteString("audio", Formats.Name(audio));
        }
        w.WriteEndObject();
    }

    internal static GGenVideoFormats Read(JsonElement e) => new()
    {
        Video = Formats.Video(Json.OptString(e, "video")),
        Images = Formats.Image(Json.OptString(e, "images")),
        Image = Formats.Image(Json.OptString(e, "image")),
        Frame = Json.OptInt(e, "frame"),
        Audio = Formats.Audio(Json.OptString(e, "audio")),
    };
}

/// <summary>A model file. Leave <see cref="File"/> empty for the registered default.</summary>
public record GGenComponent
{
    /// <summary>A path relative to a model dir.</summary>
    public string? File { get; set; }

    /// <summary>Checked when the file is downloaded from <see cref="Url"/>.</summary>
    public string? Sha256 { get; set; }

    /// <summary>The HTTP or HTTPS source used when <see cref="File"/> is missing.</summary>
    public string? Url { get; set; }

    internal virtual void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        WriteFields(w);
        w.WriteEndObject();
    }

    private protected void WriteFields(Utf8JsonWriter w)
    {
        if (File != null)
        {
            w.WriteString("file", File);
        }
        if (Sha256 != null)
        {
            w.WriteString("sha256", Sha256);
        }
        if (Url != null)
        {
            w.WriteString("url", Url);
        }
    }

    internal static GGenComponent Read(JsonElement e) =>
        new() { File = Json.OptString(e, "file"), Sha256 = Json.OptString(e, "sha256"), Url = Json.OptString(e, "url") };
}

/// <summary>A <see cref="GGenComponent"/> with LoRA adapters applied in order.</summary>
public sealed record GGenComponentWithLoras : GGenComponent
{
    public List<GGenLora> Loras { get; set; } = [];

    internal override void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        WriteFields(w);
        if (Loras.Count > 0)
        {
            Json.List(w, "loras", Loras, (w, l) => l.Write(w));
        }
        w.WriteEndObject();
    }

    internal static new GGenComponentWithLoras Read(JsonElement e) => new()
    {
        File = Json.OptString(e, "file"),
        Sha256 = Json.OptString(e, "sha256"),
        Url = Json.OptString(e, "url"),
        Loras = Json.List(e, "loras", GGenLora.Read),
    };
}

/// <summary>A LoRA adapter. A <see cref="Strength"/> of <c>null</c> is 1.</summary>
public sealed record GGenLora
{
    public string File { get; set; } = "";

    public string? Sha256 { get; set; }

    public string? Url { get; set; }

    public double? Strength { get; set; }

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        w.WriteString("file", File);
        if (Sha256 != null)
        {
            w.WriteString("sha256", Sha256);
        }
        if (Url != null)
        {
            w.WriteString("url", Url);
        }
        if (Strength is { } strength)
        {
            w.WriteNumber("strength", strength);
        }
        w.WriteEndObject();
    }

    internal static GGenLora Read(JsonElement e) => new()
    {
        File = Json.String(e, "file"),
        Sha256 = Json.OptString(e, "sha256"),
        Url = Json.OptString(e, "url"),
        Strength = Json.OptDouble(e, "strength"),
    };
}
