import type { components } from "./openapi.ts";

export type GGenErrorCode =
  | components["schemas"]["ErrorCode"]
  | "BINARY_UNAVAILABLE"
  | "PROCESS_EXITED"
  | "CANCELLED";

export type GGenLogRecord = components["schemas"]["LogRecord"];

export interface GGenErrorDetails {
  field?: string | undefined;
  log?: GGenLogRecord[] | undefined;
  stderr?: string | undefined;
  status?: number | undefined;
  cause?: unknown;
}

export class GGenError extends Error {
  readonly code: GGenErrorCode;
  /** The input the error is about. */
  readonly field: string | undefined;
  /** The job log of a failed job. */
  readonly log: GGenLogRecord[] | undefined;
  /** The end of the process's stderr when it exited. */
  readonly stderr: string | undefined;
  /** The HTTP status, from `GGenClient`. */
  readonly status: number | undefined;

  constructor(code: GGenErrorCode, message: string, details: GGenErrorDetails = {}) {
    super(message, details.cause === undefined ? undefined : { cause: details.cause });
    this.name = "GGenError";
    this.code = code;
    this.field = details.field;
    this.log = details.log;
    this.stderr = details.stderr;
    this.status = details.status;
  }
}
