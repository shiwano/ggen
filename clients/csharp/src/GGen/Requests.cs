using System.Text.Json;
using System.Text.Json.Nodes;

namespace GGen;

/// <summary>
/// A job request whose result is <typeparamref name="TResult"/>: a generated kind such as
/// <see cref="Krea2ImageGenerate"/>, or <see cref="GGenRawRequest"/>.
/// </summary>
public abstract class GGenRequest<TResult>
{
    private protected GGenRequest()
    {
    }

    internal abstract void Write(Utf8JsonWriter w);

    internal abstract TResult Decode(GGenRawResult result);
}

/// <summary>
/// A request of any kind with the keys of the request JSON. A string in a media input is a file
/// path.
/// </summary>
public sealed class GGenRawRequest : GGenRequest<GGenRawResult>
{
    public GGenRawRequest(string kind) => Kind = kind;

    public string Kind { get; set; }

    public JsonObject Inputs { get; set; } = [];

    public JsonObject Params { get; set; } = [];

    public JsonObject? Formats { get; set; }

    public JsonObject? Components { get; set; }

    internal override void Write(Utf8JsonWriter w)
    {
        var media = MediaInputs.Of(Kind);
        w.WriteStartObject();
        w.WriteString("kind", Kind);
        w.WritePropertyName("inputs");
        w.WriteStartObject();
        foreach (var (key, value) in Inputs)
        {
            w.WritePropertyName(key);
            if (Array.IndexOf(media, key) >= 0)
            {
                WriteMedia(w, value);
            }
            else if (value == null)
            {
                w.WriteNullValue();
            }
            else
            {
                value.WriteTo(w);
            }
        }
        w.WriteEndObject();
        w.WritePropertyName("params");
        Params.WriteTo(w);
        if (Formats != null)
        {
            w.WritePropertyName("formats");
            Formats.WriteTo(w);
        }
        if (Components != null)
        {
            w.WritePropertyName("components");
            Components.WriteTo(w);
        }
        w.WriteEndObject();
    }

    private static void WriteMedia(Utf8JsonWriter w, JsonNode? value)
    {
        switch (value)
        {
            case JsonValue v when v.TryGetValue<string>(out var path):
                w.WriteStartObject();
                GGenMedia.WriteFields(w, path, null);
                w.WriteEndObject();
                break;
            case JsonArray items:
                w.WriteStartArray();
                foreach (var item in items)
                {
                    WriteMedia(w, item);
                }
                w.WriteEndArray();
                break;
            case JsonObject media:
                w.WriteStartObject();
                foreach (var (key, field) in media)
                {
                    w.WritePropertyName(key);
                    if (key == "path" && field is JsonValue p && p.TryGetValue<string>(out var path) && path.Length > 0)
                    {
                        w.WriteStringValue(System.IO.Path.GetFullPath(path));
                    }
                    else if ((key == "frames" || key == "audio") && field != null)
                    {
                        WriteMedia(w, field);
                    }
                    else if (field == null)
                    {
                        w.WriteNullValue();
                    }
                    else
                    {
                        field.WriteTo(w);
                    }
                }
                w.WriteEndObject();
                break;
            case null:
                w.WriteNullValue();
                break;
            default:
                value.WriteTo(w);
                break;
        }
    }

    internal override GGenRawResult Decode(GGenRawResult result) => result;
}

/// <summary>Downloads the components <see cref="Kind"/> loads: the defaults, with any of <see cref="Components"/> in their place.</summary>
public sealed class GGenFetchRequest : GGenRequest<GGenRawResult>
{
    public GGenFetchRequest(string kind) => Kind = kind;

    public string Kind { get; set; }

    public Dictionary<string, GGenComponentWithLoras> Components { get; set; } = [];

    /// <summary>Computes the SHA-256 of each weight already in the model dirs instead of trusting its record.</summary>
    public bool Verify { get; set; }

    internal override void Write(Utf8JsonWriter w)
    {
        w.WriteStartObject();
        w.WriteString("kind", "fetch");
        if (Verify)
        {
            w.WriteBoolean("verify", true);
        }
        w.WritePropertyName("model");
        w.WriteStartObject();
        w.WriteString("kind", Kind);
        if (Components.Count > 0)
        {
            w.WritePropertyName("components");
            w.WriteStartObject();
            foreach (var (key, component) in Components.OrderBy(c => c.Key, StringComparer.Ordinal))
            {
                w.WritePropertyName(key);
                component.Write(w);
            }
            w.WriteEndObject();
        }
        w.WriteEndObject();
        w.WriteEndObject();
    }

    internal override GGenRawResult Decode(GGenRawResult result) => result;

    public static implicit operator GGenFetchRequest(string kind) => new(kind);
}
