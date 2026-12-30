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
