using System.Globalization;
using System.Text.Json;
using System.Text.RegularExpressions;

namespace GGen;

/// <summary>A Runpod Pod that a session starts and relays its jobs to, as <see cref="GGenOptions.Runpod"/>.</summary>
public sealed class GGenRunpodOptions
{
    /// <summary>The GPU IDs, such as <c>NVIDIA A40</c>, tried in order until one can be placed.</summary>
    public IList<string> Gpu { get; set; } = new List<string>();

    /// <summary><c>--runpod-name</c>: the Pod is <c>ggen-&lt;Name&gt;</c>, and a session of the same name reuses it. <c>null</c> is a random name.</summary>
    public string? Name { get; set; }

    /// <summary><c>--runpod-container-disk</c>: the GB of the Pod's container disk, which holds the weights. <c>null</c> is 100.</summary>
    public int? ContainerDisk { get; set; }

    /// <summary>
    /// <c>--runpod-unused-timeout</c>: the seconds the Pod stays once no session or job uses it, at least 60. <c>null</c> is 300.
    /// A reused Pod keeps the value it was created with.
    /// </summary>
    public int? UnusedTimeout { get; set; }

    /// <summary><c>null</c> is the <c>RUNPOD_API_KEY</c> environment variable.</summary>
    public string? ApiKey { get; set; }
}

/// <summary>
/// The start of the instance of a session on a GPU cloud, until its server answers: <see cref="Status"/> is
/// <c>creating</c> the instance, <c>starting</c> its container, or <c>waiting</c> for its server.
/// </summary>
public sealed record GGenProvision(string Name, string Status, long ElapsedMs);

/// <summary>
/// An instance a session started on a GPU cloud, as <c>ggen instances list</c> gives it. <see cref="Id"/> is the
/// provider's, <see cref="Name"/> the session's, <see cref="Url"/> the URL of its server, for opening a session with
/// <see cref="GGenOptions.Url"/>, and <see cref="Jobs"/> the queued and running jobs, or null when its server does not
/// answer.
/// </summary>
public sealed record GGenInstance(string Provider, string Id, string Name, string Gpu, string Status, string CreatedAt, string Url, int? Jobs);

internal static class Runpod
{
    private static readonly Regex NamePattern = new(@"\A[a-z0-9-]{1,32}\z");

    public static void CheckName(string? name, string field)
    {
        if (name == null || !NamePattern.IsMatch(name))
        {
            throw new GGenException(GGenErrorCode.InputInvalid, $"{field}: expected 1 to 32 of a-z, 0-9 and -", field);
        }
    }

    public static void Check(GGenRunpodOptions runpod)
    {
        if (runpod.Gpu.Count == 0 || runpod.Gpu.Any(string.IsNullOrEmpty))
        {
            throw new GGenException(GGenErrorCode.InputInvalid, "runpod.gpu: expected GPU IDs", "runpod.gpu");
        }
        if (runpod.Name != null)
        {
            CheckName(runpod.Name, "runpod.name");
        }
        foreach (var (field, value, least) in new[] { ("containerDisk", runpod.ContainerDisk, 1), ("unusedTimeout", runpod.UnusedTimeout, 60) })
        {
            if (value < least)
            {
                throw new GGenException(GGenErrorCode.InputInvalid, $"runpod.{field}: expected an integer of at least {least}", $"runpod.{field}");
            }
        }
    }

    public static List<string> Args(GGenOptions options, Dictionary<string, string> env)
    {
        var runpod = options.Runpod!;
        var name = runpod.Name ?? Guid.NewGuid().ToString("N").Substring(0, 16);
        var args = new List<string> { $"--runpod-name={name}" };
        args.AddRange(runpod.Gpu.Select(gpu => $"--runpod-gpu={gpu}"));
        if (runpod.ContainerDisk is { } disk)
        {
            args.Add($"--runpod-container-disk={disk.ToString(CultureInfo.InvariantCulture)}");
        }
        if (runpod.UnusedTimeout is { } timeout)
        {
            args.Add($"--runpod-unused-timeout={timeout.ToString(CultureInfo.InvariantCulture)}");
        }
        if (runpod.ApiKey != null)
        {
            env["RUNPOD_API_KEY"] = runpod.ApiKey;
        }
        if (options.ApiKey != null)
        {
            env["GGEN_API_KEY"] = options.ApiKey;
        }
        if (options.HfToken != null)
        {
            env["HF_TOKEN"] = options.HfToken;
        }
        if (options.CivitaiToken != null)
        {
            env["CIVITAI_TOKEN"] = options.CivitaiToken;
        }
        return args;
    }

    /// <summary>Runs <c>ggen instances</c> with <paramref name="args"/> and gives the instances it prints, or the error it prints.</summary>
    public static async Task<IReadOnlyList<GGenInstance>> Instances(GGenOptions? options, string[] args, CancellationToken ct)
    {
        options ??= new GGenOptions();
        var backend = Backends.Relay(Os.Platform() ?? throw Binary.Unavailable("unsupported platform"));
        var resolved = await Resolver.Resolve(options.Binary(), backend, ct).ConfigureAwait(false);
        var env = new Dictionary<string, string>();
        if (options.Runpod?.ApiKey is { } apiKey)
        {
            env["RUNPOD_API_KEY"] = apiKey;
        }
        string[] command = ["instances", .. args];
        var (code, stdout, stderr) = await Binary.Exec(resolved.Path, command, env, ct).ConfigureAwait(false);
        JsonElement printed;
        try
        {
            using var doc = JsonDocument.Parse(stdout);
            printed = doc.RootElement.Clone();
        }
        catch (JsonException)
        {
            printed = default;
        }
        if (code != 0)
        {
            if (Json.TryGet(printed, "error", out _))
            {
                throw Errors.Read(printed).WithStderr(stderr);
            }
            throw new GGenException(GGenErrorCode.ProcessExited, $"{string.Join(" ", [resolved.Path, .. command])} exited with {code}", stderr: stderr);
        }
        if (printed.ValueKind != JsonValueKind.Array)
        {
            throw new GGenException(GGenErrorCode.ProcessExited, $"{string.Join(" ", [resolved.Path, .. command])} printed no instances", stderr: stderr);
        }
        return printed.EnumerateArray().Select(i => new GGenInstance(
            Json.String(i, "provider"),
            Json.String(i, "id"),
            Json.String(i, "name"),
            Json.String(i, "gpu"),
            Json.String(i, "status"),
            Json.String(i, "createdAt"),
            Json.String(i, "url"),
            Json.OptInt(i, "jobs"))).ToList();
    }
}
