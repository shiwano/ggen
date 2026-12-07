namespace GGen;

/// <summary>One line of a job log.</summary>
public sealed record GGenLogRecord(string Level, string Message);

/// <summary>
/// Every failure of this package but a cancellation through a <see cref="CancellationToken"/>,
/// which is an <see cref="OperationCanceledException"/>.
/// </summary>
public sealed class GGenException : Exception
{
    public GGenException(GGenErrorCode code, string message, string? field = null, IReadOnlyList<GGenLogRecord>? log = null, string? stderr = null)
        : base(message)
    {
        Code = code;
        Field = field;
        Log = log ?? [];
        Stderr = stderr;
    }

    public GGenErrorCode Code { get; }

    /// <summary>The request field that caused the error, such as <c>params.steps</c>.</summary>
    public string? Field { get; }

    /// <summary>The log of a failed job.</summary>
    public IReadOnlyList<GGenLogRecord> Log { get; }

    /// <summary>The end of the process's stderr, for <see cref="GGenErrorCode.ProcessExited"/>.</summary>
    public string? Stderr { get; }

    internal GGenException WithLog(IReadOnlyList<GGenLogRecord> log) => new(Code, Message, Field, log, Stderr);

    internal GGenException WithStderr(string stderr) => new(Code, Message, Field, Log, stderr);

    public override string ToString() => $"ggen: {ErrorCodes.Name(Code)}: {Message}";
}
