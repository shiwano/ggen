using System.Text.Json;

namespace GGen;

internal static class Json
{
    /// <summary>Whether every surrogate of <paramref name="text"/> is in a pair, so that it has a UTF-8 form.</summary>
    public static bool WellFormed(string text)
    {
        for (var i = 0; i < text.Length; i++)
        {
            if (char.IsSurrogatePair(text, i))
            {
                i++;
            }
            else if (char.IsSurrogate(text[i]))
            {
                return false;
            }
        }
        return true;
    }

    public static bool TryGet(JsonElement e, string key, out JsonElement value)
    {
        if (e.ValueKind == JsonValueKind.Object && e.TryGetProperty(key, out value) && value.ValueKind != JsonValueKind.Null)
        {
            return true;
        }
        value = default;
        return false;
    }

    public static JsonElement Get(JsonElement e, string key) => TryGet(e, key, out var value) ? value : default;

    public static string? OptString(JsonElement e, string key) =>
        TryGet(e, key, out var v) && v.ValueKind == JsonValueKind.String ? v.GetString() : null;

    public static string String(JsonElement e, string key) => OptString(e, key) ?? "";

    public static int? OptInt(JsonElement e, string key) =>
        TryGet(e, key, out var v) && v.ValueKind == JsonValueKind.Number && v.TryGetInt32(out var n) ? n : null;

    public static int Int(JsonElement e, string key) => OptInt(e, key) ?? 0;

    public static long? OptLong(JsonElement e, string key) =>
        TryGet(e, key, out var v) && v.ValueKind == JsonValueKind.Number && v.TryGetInt64(out var n) ? n : null;

    public static long Long(JsonElement e, string key) => OptLong(e, key) ?? 0;

    public static double? OptDouble(JsonElement e, string key) =>
        TryGet(e, key, out var v) && v.ValueKind == JsonValueKind.Number ? v.GetDouble() : null;

    public static double Double(JsonElement e, string key) => OptDouble(e, key) ?? 0;

    public static bool? OptBool(JsonElement e, string key) =>
        TryGet(e, key, out var v) && (v.ValueKind == JsonValueKind.True || v.ValueKind == JsonValueKind.False) ? v.GetBoolean() : null;

    public static bool Bool(JsonElement e, string key) => OptBool(e, key) ?? false;

    public static List<T> List<T>(JsonElement e, string key, Func<JsonElement, T> read)
    {
        var list = new List<T>();
        if (TryGet(e, key, out var v) && v.ValueKind == JsonValueKind.Array)
        {
            foreach (var item in v.EnumerateArray())
            {
                list.Add(read(item));
            }
        }
        return list;
    }

    public static List<T>? OptList<T>(JsonElement e, string key, Func<JsonElement, T> read) =>
        TryGet(e, key, out var v) && v.ValueKind == JsonValueKind.Array ? List(e, key, read) : null;

    public static T? Object<T>(JsonElement e, string key, Func<JsonElement, T> read)
        where T : class =>
        TryGet(e, key, out var v) && v.ValueKind == JsonValueKind.Object ? read(v) : null;

    public static void List<T>(Utf8JsonWriter w, string key, List<T> items, Action<Utf8JsonWriter, T> write)
    {
        w.WritePropertyName(key);
        w.WriteStartArray();
        foreach (var item in items)
        {
            write(w, item);
        }
        w.WriteEndArray();
    }
}
