package io.github.shiwano.ggen;

import java.util.List;

/** Every failure of this package but a cancellation. */
public final class GGenException extends RuntimeException {
  private static final long serialVersionUID = 1L;

  private final GGenErrorCode code;
  private final String field;
  private final transient List<GGenLogRecord> log;
  private final String stderr;
  transient boolean exited;

  GGenException(GGenErrorCode code, String message) {
    this(code, message, null, null, null);
  }

  GGenException(
      GGenErrorCode code, String message, String field, List<GGenLogRecord> log, String stderr) {
    super(message);
    this.code = code;
    this.field = field;
    this.log = log;
    this.stderr = stderr;
  }

  static GGenException invalid(String field, String message) {
    return new GGenException(GGenErrorCode.INPUT_INVALID, message, field, null, null);
  }

  static GGenException unavailable(String message) {
    return new GGenException(GGenErrorCode.BINARY_UNAVAILABLE, message);
  }

  /** The kind of the failure. */
  public GGenErrorCode code() {
    return code;
  }

  /** The request field that caused the failure, such as {@code params.steps}, or null. */
  public String field() {
    return field;
  }

  /** The log of a failed job, or null. */
  public List<GGenLogRecord> log() {
    return log;
  }

  /**
   * The end of the process's stderr, for {@link GGenErrorCode#PROCESS_EXITED} and a failed {@code
   * ggen bundle}, or null.
   */
  public String stderr() {
    return stderr;
  }

  @Override
  public String toString() {
    return "GGenException: " + code + ": " + getMessage();
  }
}
