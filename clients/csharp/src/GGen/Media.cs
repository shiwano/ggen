using System.Text.Json;

namespace GGen;

public sealed partial record GGenMedia
{
    public GGenMedia()
    {
    }

    public GGenMedia(string path) => Path = path;

    public static implicit operator GGenMedia(string path) => new(path);
}

public sealed partial record GGenGuideMedia
{
    public GGenGuideMedia()
    {
    }

    public GGenGuideMedia(string path, int frame)
    {
        Path = path;
        Frame = frame;
    }
}

public sealed partial record GGenTake
{
    public GGenTake()
    {
    }

    public GGenTake(string text, GGenMedia audio)
    {
        Text = text;
        Audio = audio;
    }
}

public sealed partial record GGenVoiceReference
{
    public GGenVoiceReference()
    {
    }

    public GGenVoiceReference(GGenMedia audio, string? text = null)
    {
        Audio = audio;
        Text = text;
    }
}

public sealed partial record GGenVideoInput
{
    public static GGenVideoInput FromFrames(IEnumerable<GGenMedia> frames, double fps, GGenMedia? audio = null) =>
        new() { Frames = [.. frames], Fps = fps, Audio = audio };

    public static implicit operator GGenVideoInput(string path) => new() { File = path };

    public static implicit operator GGenVideoInput(GGenMedia file) => new() { File = file };
}

public sealed partial record GGenPoint
{
    public GGenPoint()
    {
    }

    public GGenPoint(int x, int y, bool? foreground = null)
    {
        X = x;
        Y = y;
        Foreground = foreground;
    }
}

public sealed partial record GGenBox
{
    public GGenBox()
    {
    }

    public GGenBox(int x0, int y0, int x1, int y1)
    {
        X0 = x0;
        Y0 = y0;
        X1 = x1;
        Y1 = y1;
    }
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

/// <summary>A transcript output format.</summary>
public enum GGenTranscriptFormat
{
    Json,
}

/// <summary>A beats output format.</summary>
public enum GGenBeatsFormat
{
    Json,
}

/// <summary>A raster output format.</summary>
public enum GGenRasterFormat
{
    F32,
}

/// <summary>An embedding output format.</summary>
public enum GGenEmbeddingFormat
{
    Json,
}

/// <summary>A detections output format.</summary>
public enum GGenDetectionsFormat
{
    Json,
}

/// <summary>A shots output format.</summary>
public enum GGenShotsFormat
{
    Json,
}

/// <summary>A tracks output format.</summary>
public enum GGenTracksFormat
{
    Json,
}

/// <summary>A poses output format.</summary>
public enum GGenPosesFormat
{
    Json,
}

/// <summary>A faces output format.</summary>
public enum GGenFacesFormat
{
    Json,
}

/// <summary>A caption output format.</summary>
public enum GGenCaptionFormat
{
    Json,
}

/// <summary>A classes output format.</summary>
public enum GGenClassesFormat
{
    Json,
}

/// <summary>A trajectories output format.</summary>
public enum GGenTrajectoriesFormat
{
    Json,
}

internal static class Formats
{
    public static string Name(GGenAudioFormat format) => format == GGenAudioFormat.Ogg ? "ogg" : "wav";

    public static string Name(GGenVideoFormat format) => "webm";

    public static string Name(GGenImageFormat format) => "png";

    public static string Name(GGenTranscriptFormat format) => "json";

    public static string Name(GGenBeatsFormat format) => "json";

    public static string Name(GGenRasterFormat format) => "f32";

    public static string Name(GGenEmbeddingFormat format) => "json";

    public static string Name(GGenDetectionsFormat format) => "json";

    public static string Name(GGenShotsFormat format) => "json";

    public static string Name(GGenTracksFormat format) => "json";

    public static string Name(GGenPosesFormat format) => "json";

    public static string Name(GGenFacesFormat format) => "json";

    public static string Name(GGenCaptionFormat format) => "json";

    public static string Name(GGenClassesFormat format) => "json";

    public static string Name(GGenTrajectoriesFormat format) => "json";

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

    public static GGenTranscriptFormat? Transcript(string? name) => name switch
    {
        "json" => GGenTranscriptFormat.Json,
        _ => null,
    };

    public static GGenBeatsFormat? Beats(string? name) => name switch
    {
        "json" => GGenBeatsFormat.Json,
        _ => null,
    };

    public static GGenRasterFormat? Raster(string? name) => name switch
    {
        "f32" => GGenRasterFormat.F32,
        _ => null,
    };

    public static GGenEmbeddingFormat? Embedding(string? name) => name switch
    {
        "json" => GGenEmbeddingFormat.Json,
        _ => null,
    };

    public static GGenDetectionsFormat? Detections(string? name) => name switch
    {
        "json" => GGenDetectionsFormat.Json,
        _ => null,
    };

    public static GGenShotsFormat? Shots(string? name) => name switch
    {
        "json" => GGenShotsFormat.Json,
        _ => null,
    };

    public static GGenTracksFormat? Tracks(string? name) => name switch
    {
        "json" => GGenTracksFormat.Json,
        _ => null,
    };

    public static GGenPosesFormat? Poses(string? name) => name switch
    {
        "json" => GGenPosesFormat.Json,
        _ => null,
    };

    public static GGenFacesFormat? Faces(string? name) => name switch
    {
        "json" => GGenFacesFormat.Json,
        _ => null,
    };

    public static GGenCaptionFormat? Caption(string? name) => name switch
    {
        "json" => GGenCaptionFormat.Json,
        _ => null,
    };

    public static GGenClassesFormat? Classes(string? name) => name switch
    {
        "json" => GGenClassesFormat.Json,
        _ => null,
    };

    public static GGenTrajectoriesFormat? Trajectories(string? name) => name switch
    {
        "json" => GGenTrajectoriesFormat.Json,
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

/// <summary>The output formats of a transcription operation. <c>null</c> is JSON.</summary>
public sealed record GGenTranscriptFormats
{
    public GGenTranscriptFormat? Transcript { get; set; }

    internal bool IsDefault => Transcript == null;

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        if (Transcript is { } transcript)
        {
            w.WriteString("transcript", Formats.Name(transcript));
        }
        w.WriteEndObject();
    }

    internal static GGenTranscriptFormats Read(JsonElement e) => new() { Transcript = Formats.Transcript(Json.OptString(e, "transcript")) };
}

/// <summary>The output formats of a beat tracking operation. <c>null</c> is JSON.</summary>
public sealed record GGenBeatsFormats
{
    public GGenBeatsFormat? Beats { get; set; }

    internal bool IsDefault => Beats == null;

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        if (Beats is { } beats)
        {
            w.WriteString("beats", Formats.Name(beats));
        }
        w.WriteEndObject();
    }

    internal static GGenBeatsFormats Read(JsonElement e) => new() { Beats = Formats.Beats(Json.OptString(e, "beats")) };
}

/// <summary>The output formats of an estimation operation. <c>null</c> is float32.</summary>
public sealed record GGenRasterFormats
{
    public GGenRasterFormat? Raster { get; set; }

    internal bool IsDefault => Raster == null;

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        if (Raster is { } raster)
        {
            w.WriteString("raster", Formats.Name(raster));
        }
        w.WriteEndObject();
    }

    internal static GGenRasterFormats Read(JsonElement e) => new() { Raster = Formats.Raster(Json.OptString(e, "raster")) };
}

/// <summary>The output formats of an embedding operation. <c>null</c> is JSON.</summary>
public sealed record GGenEmbeddingFormats
{
    public GGenEmbeddingFormat? Embedding { get; set; }

    internal bool IsDefault => Embedding == null;

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        if (Embedding is { } embedding)
        {
            w.WriteString("embedding", Formats.Name(embedding));
        }
        w.WriteEndObject();
    }

    internal static GGenEmbeddingFormats Read(JsonElement e) => new() { Embedding = Formats.Embedding(Json.OptString(e, "embedding")) };
}

/// <summary>The output formats of a detection operation. <c>null</c> is JSON.</summary>
public sealed record GGenDetectionsFormats
{
    public GGenDetectionsFormat? Detections { get; set; }

    internal bool IsDefault => Detections == null;

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        if (Detections is { } detections)
        {
            w.WriteString("detections", Formats.Name(detections));
        }
        w.WriteEndObject();
    }

    internal static GGenDetectionsFormats Read(JsonElement e) => new() { Detections = Formats.Detections(Json.OptString(e, "detections")) };
}

/// <summary>The output formats of a shot detection. <c>null</c> is JSON.</summary>
public sealed record GGenShotsFormats
{
    public GGenShotsFormat? Shots { get; set; }

    internal bool IsDefault => Shots == null;

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        if (Shots is { } shots)
        {
            w.WriteString("shots", Formats.Name(shots));
        }
        w.WriteEndObject();
    }

    internal static GGenShotsFormats Read(JsonElement e) => new() { Shots = Formats.Shots(Json.OptString(e, "shots")) };
}

/// <summary>The output formats of a object tracking. <c>null</c> is JSON.</summary>
public sealed record GGenTracksFormats
{
    public GGenTracksFormat? Tracks { get; set; }

    internal bool IsDefault => Tracks == null;

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        if (Tracks is { } tracks)
        {
            w.WriteString("tracks", Formats.Name(tracks));
        }
        w.WriteEndObject();
    }

    internal static GGenTracksFormats Read(JsonElement e) => new() { Tracks = Formats.Tracks(Json.OptString(e, "tracks")) };
}

/// <summary>The output formats of a pose estimation. <c>null</c> is JSON.</summary>
public sealed record GGenPosesFormats
{
    public GGenPosesFormat? Poses { get; set; }

    internal bool IsDefault => Poses == null;

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        if (Poses is { } poses)
        {
            w.WriteString("poses", Formats.Name(poses));
        }
        w.WriteEndObject();
    }

    internal static GGenPosesFormats Read(JsonElement e) => new() { Poses = Formats.Poses(Json.OptString(e, "poses")) };
}

/// <summary>The output formats of a face detection. <c>null</c> is JSON.</summary>
public sealed record GGenFacesFormats
{
    public GGenFacesFormat? Faces { get; set; }

    internal bool IsDefault => Faces == null;

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        if (Faces is { } faces)
        {
            w.WriteString("faces", Formats.Name(faces));
        }
        w.WriteEndObject();
    }

    internal static GGenFacesFormats Read(JsonElement e) => new() { Faces = Formats.Faces(Json.OptString(e, "faces")) };
}

/// <summary>The output formats of a captioning. <c>null</c> is JSON.</summary>
public sealed record GGenCaptionFormats
{
    public GGenCaptionFormat? Caption { get; set; }

    internal bool IsDefault => Caption == null;

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        if (Caption is { } caption)
        {
            w.WriteString("caption", Formats.Name(caption));
        }
        w.WriteEndObject();
    }

    internal static GGenCaptionFormats Read(JsonElement e) => new() { Caption = Formats.Caption(Json.OptString(e, "caption")) };
}

/// <summary>The output formats of a classification. <c>null</c> is JSON.</summary>
public sealed record GGenClassesFormats
{
    public GGenClassesFormat? Classes { get; set; }

    internal bool IsDefault => Classes == null;

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        if (Classes is { } classes)
        {
            w.WriteString("classes", Formats.Name(classes));
        }
        w.WriteEndObject();
    }

    internal static GGenClassesFormats Read(JsonElement e) => new() { Classes = Formats.Classes(Json.OptString(e, "classes")) };
}

/// <summary>The output formats of a point tracking. <c>null</c> is JSON.</summary>
public sealed record GGenTrajectoriesFormats
{
    public GGenTrajectoriesFormat? Trajectories { get; set; }

    internal bool IsDefault => Trajectories == null;

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        if (Trajectories is { } trajectories)
        {
            w.WriteString("trajectories", Formats.Name(trajectories));
        }
        w.WriteEndObject();
    }

    internal static GGenTrajectoriesFormats Read(JsonElement e) => new() { Trajectories = Formats.Trajectories(Json.OptString(e, "trajectories")) };
}

/// <summary>
/// The output formats of a video operation: at most one of <see cref="Video"/>, <see cref="Images"/>,
/// <see cref="Image"/>, <see cref="Audio"/> and <see cref="Raster"/>, which names the output; none is a WebM <c>video</c>.
/// </summary>
public sealed record GGenVideoFormats
{
    /// <summary>The video with its audio, as <c>video</c>.</summary>
    public GGenVideoFormat? Video { get; set; }

    /// <summary>The 0-based frames to return beside the video, as PNG in <c>frames</c>; a negative one counts from the end.</summary>
    public List<int>? Frames { get; set; }

    /// <summary>Every frame, as <c>frames</c>.</summary>
    public GGenImageFormat? Images { get; set; }

    /// <summary>The frame <see cref="Frame"/> alone, as <c>image</c>.</summary>
    public GGenImageFormat? Image { get; set; }

    /// <summary>The 0-based frame to return with <see cref="Image"/>, which requires it; a negative one counts from the end.</summary>
    public int? Frame { get; set; }

    /// <summary>The audio alone, as <c>audio</c>.</summary>
    public GGenAudioFormat? Audio { get; set; }

    /// <summary>The float32 values of every frame.</summary>
    public GGenRasterFormat? Raster { get; set; }

    internal bool IsDefault => Video == null && Frames == null && Images == null && Image == null && Frame == null && Audio == null && Raster == null;

    internal void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        if (Video is { } video)
        {
            w.WriteString("video", Formats.Name(video));
        }
        if (Frames is { } frames)
        {
            Json.List(w, "frames", frames, (w, x) => w.WriteNumberValue(x));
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
        if (Raster is { } raster)
        {
            w.WriteString("raster", Formats.Name(raster));
        }
        w.WriteEndObject();
    }

    internal static GGenVideoFormats Read(JsonElement e) => new()
    {
        Video = Formats.Video(Json.OptString(e, "video")),
        Frames = Json.OptList(e, "frames", x => x.GetInt32()),
        Images = Formats.Image(Json.OptString(e, "images")),
        Image = Formats.Image(Json.OptString(e, "image")),
        Frame = Json.OptInt(e, "frame"),
        Audio = Formats.Audio(Json.OptString(e, "audio")),
        Raster = Formats.Raster(Json.OptString(e, "raster")),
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
    /// <summary><c>null</c> is the registered default ones; an empty list is none.</summary>
    public List<GGenLora>? Loras { get; set; }

    internal override void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        WriteFields(w);
        if (Loras != null)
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
        Loras = Json.OptList(e, "loras", GGenLora.Read),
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
