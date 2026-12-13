// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/** The kind of a {@link GGenException}. */
public enum GGenErrorCode {
  /** The server's {@code INPUT_INVALID}. */
  INPUT_INVALID,
  /** The server's {@code UNSUPPORTED}. */
  UNSUPPORTED,
  /** The server's {@code MODEL_UNAVAILABLE}. */
  MODEL_UNAVAILABLE,
  /** The server's {@code NOT_FOUND}. */
  NOT_FOUND,
  /** The server's {@code JOB_CONFLICT}. */
  JOB_CONFLICT,
  /** The server's {@code UNAUTHORIZED}. */
  UNAUTHORIZED,
  /** The server's {@code PAYLOAD_TOO_LARGE}. */
  PAYLOAD_TOO_LARGE,
  /** The server's {@code REQUEST_TIMEOUT}. */
  REQUEST_TIMEOUT,
  /** The server's {@code OUT_OF_MEMORY}. */
  OUT_OF_MEMORY,
  /** The server's {@code CANCELLED}. */
  CANCELLED,
  /** The server's {@code VERSION_MISMATCH}. */
  VERSION_MISMATCH,
  /** The server's {@code PROVIDER_FAILED}. */
  PROVIDER_FAILED,
  /** The server's {@code SERVER_STOPPING}. */
  SERVER_STOPPING,
  /** The server's {@code INTERNAL}. */
  INTERNAL,
  /** A binary that could not be downloaded or verified, or is missing with download off. */
  BINARY_UNAVAILABLE,
  /** A ggen process that failed to start or exited. */
  PROCESS_EXITED;

  static GGenErrorCode of(String code) {
    for (GGenErrorCode value : values()) {
      if (value.name().equals(code)) {
        return value;
      }
    }
    return INTERNAL;
  }
}
