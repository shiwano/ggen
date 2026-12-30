import { type ChildProcessWithoutNullStreams, spawn } from "node:child_process";
import { randomUUID } from "node:crypto";
import { createInterface } from "node:readline";
import { GGenError } from "./errors.ts";
import { requestJson } from "./json.ts";
import type { components } from "./openapi.ts";

type S = components["schemas"];
export type SessionEvent = S["SessionEvent"];
export type SessionSucceeded = S["SessionSucceeded"];

const STDERR_TAIL = 16 * 1024;
/** The default `--max-job-bytes` of `ggen session`. */
const MAX_LINE_BYTES = 16 << 20;

export interface JobHandlers {
  onStatus?: ((message: S["SessionStatus"]) => unknown) | undefined;
  onLog?: ((message: S["SessionLog"]) => unknown) | undefined;
}

interface Pending extends JobHandlers {
  resolve(message: SessionSucceeded): void;
  reject(error: unknown): void;
  /** What a handler threw; the job is being cancelled and rejects with it. */
  failure?: { error: unknown } | undefined;
  /** Handlers still running; success waits for them. */
  running: Promise<void>[];
}

export interface Submission {
  done: Promise<SessionSucceeded>;
  /** Cancels this submission's job; does nothing once it settled or if it was refused. */
  cancel(): void;
}

/** One `ggen session` process and the JSON lines exchanged with it. */
export class Session {
  /** The backend the ready event reported. */
  readonly backend: S["Health"]["backend"];
  readonly #child: ChildProcessWithoutNullStreams;
  readonly #pending = new Map<string, Pending>();
  readonly #queries = new Map<
    string,
    { resolve(health: S["Health"]): void; reject(error: unknown): void }
  >();
  readonly #exited: Promise<void>;
  #stderr: () => string;
  #closing = false;
  /** Jobs that succeeded but wait for their progress handlers. */
  #waiting = 0;
  #exitError: GGenError | undefined;

  private constructor(
    child: ChildProcessWithoutNullStreams,
    health: S["Health"],
    exited: Promise<void>,
    stderr: () => string,
  ) {
    this.#child = child;
    this.backend = health.backend;
    this.#exited = exited;
    this.#stderr = stderr;
    this.#unref();
  }

  static async start(
    binary: string,
    args: string[],
    env: NodeJS.ProcessEnv,
    onProvision?: (message: S["SessionProvision"]) => void,
  ): Promise<Session> {
    const child = spawn(binary, ["session", ...args], { env, windowsHide: true });
    let stderr = "";
    child.stderr.setEncoding("utf8").on("data", (chunk: string) => {
      stderr = (stderr + chunk).slice(-STDERR_TAIL);
    });
    child.stdin.on("error", () => {});
    const lines = createInterface({ input: child.stdout });
    let session: Session | undefined;
    let settle: { resolve(s: Session): void; reject(e: unknown): void };
    const ready = new Promise<Session>((resolve, reject) => (settle = { resolve, reject }));
    lines.on("line", (line) => {
      const message = parse(line);
      if (!message) return;
      if (session) return session.#receive(message);
      if (message.type === "provision") {
        try {
          onProvision?.(message);
        } catch (error) {
          settle.reject(error);
          child.stdin.end();
        }
      } else if (message.type === "ready") {
        const reason = unreadable(message);
        if (reason) {
          settle.reject(new GGenError("INTERNAL", reason));
          child.stdin.end();
          return;
        }
        session = new Session(child, message.health, exited, () => stderr);
        settle.resolve(session);
      } else if (message.type === "error") {
        settle.reject(fromDetail(message.error, { stderr }));
        child.stdin.end();
      }
    });
    const exited = new Promise<void>((resolve) => {
      child.once("error", (cause) => {
        settle.reject(new GGenError("PROCESS_EXITED", `${binary}: ${cause.message}`, { cause }));
      });
      child.once("close", (code, signal) => {
        const error = new GGenError("PROCESS_EXITED", `${binary} exited with ${signal ?? code}`, {
          stderr,
        });
        settle.reject(error);
        if (session) session.#exit(error);
        resolve();
      });
    });
    return ready;
  }

  submit(id: string, request: unknown, handlers: JobHandlers = {}): Submission {
    const refused = (error: unknown): Submission => ({
      done: Promise.reject(error),
      cancel: () => {},
    });
    if (this.#exitError) return refused(this.#exitError);
    if (this.#closing) return refused(new GGenError("PROCESS_EXITED", "the session is closed"));
    if (typeof id !== "string") {
      return refused(new GGenError("INPUT_INVALID", "id: expected a string", { field: "id" }));
    }
    if (/[\uD800-\uDFFF]/u.test(id)) {
      return refused(
        new GGenError("INPUT_INVALID", "id: not convertible to UTF-8", { field: "id" }),
      );
    }
    if (this.#pending.has(id)) {
      return refused(new GGenError("JOB_CONFLICT", `job ${id} is already running`));
    }
    let line: string;
    try {
      line = requestJson({ type: "submit", id, request });
    } catch (error) {
      return refused(error);
    }
    if (Buffer.byteLength(line) + 1 > MAX_LINE_BYTES) {
      return refused(
        new GGenError("PAYLOAD_TOO_LARGE", `the request exceeds ${MAX_LINE_BYTES} bytes`),
      );
    }
    let job!: Pending;
    const done = new Promise<SessionSucceeded>((resolve, reject) => {
      job = { ...handlers, resolve, reject, running: [] };
    });
    this.#pending.set(id, job);
    this.#ref();
    this.#send(line);
    return {
      done,
      cancel: () => {
        if (this.#pending.get(id) === job) this.#write({ type: "cancel", id });
      },
    };
  }

  /** Asks the process for the server state now. */
  health(): Promise<S["Health"]> {
    if (this.#exitError) return Promise.reject(this.#exitError);
    if (this.#closing) {
      return Promise.reject(new GGenError("PROCESS_EXITED", "the session is closed"));
    }
    const id = randomUUID();
    const done = new Promise<S["Health"]>((resolve, reject) => {
      this.#queries.set(id, { resolve, reject });
    });
    this.#ref();
    this.#write({ type: "health", id });
    return done;
  }

  /** Stops the jobs left and waits for the process to exit. */
  async close(): Promise<void> {
    this.#closing = true;
    this.#ref();
    this.#child.stdin.end();
    await this.#exited;
  }

  #write(message: S["SessionCommand"]): void {
    this.#send(JSON.stringify(message));
  }

  #send(line: string): void {
    this.#child.stdin.write(`${line}\n`);
  }

  #receive(message: SessionEvent): void {
    if (!("id" in message) || message.id === undefined) return;
    const reason = unreadable(message);
    const query = this.#queries.get(message.id);
    if (query && (message.type === "health" || message.type === "error")) {
      this.#queries.delete(message.id);
      this.#release();
      if (reason) return query.reject(new GGenError("INTERNAL", reason));
      if (message.type === "health") return query.resolve(message.health);
      return query.reject(fromDetail(message.error));
    }
    const job = this.#pending.get(message.id);
    if (!job) return;
    if (job.failure) {
      if (message.type === "status" || message.type === "log") {
        return;
      }
      this.#settle(message.id);
      return job.reject(job.failure.error);
    }
    if (reason) {
      const error = new GGenError("INTERNAL", reason);
      if (message.type === "status" || message.type === "log") {
        job.failure = { error };
        return this.#write({ type: "cancel", id: message.id });
      }
      this.#settle(message.id);
      return job.reject(error);
    }
    switch (message.type) {
      case "status":
        return this.#notify(message.id, job, () => job.onStatus?.(message));
      case "log":
        return this.#notify(message.id, job, () => job.onLog?.(message));
      case "succeeded": {
        this.#settle(message.id);
        if (job.running.length === 0) return job.resolve(message);
        this.#waiting++;
        this.#ref();
        void Promise.all(job.running).then(() => {
          this.#waiting--;
          this.#release();
          if (job.failure) job.reject(job.failure.error);
          else job.resolve(message);
        });
        return;
      }
      case "failed":
        this.#settle(message.id);
        return job.reject(fromDetail(message.error, { log: message.log }));
      case "cancelled":
        this.#settle(message.id);
        return job.reject(new GGenError("CANCELLED", `job ${message.id} was cancelled`));
      case "error":
        this.#settle(message.id);
        return job.reject(fromDetail(message.error));
    }
  }

  /** A handler that throws, or returns a promise that rejects, cancels its own job, which then rejects with that error. */
  #notify(id: string, job: Pending, handler: () => unknown): void {
    const fail = (error: unknown) => {
      if (job.failure) return;
      job.failure = { error };
      if (this.#pending.get(id) === job) this.#write({ type: "cancel", id });
    };
    try {
      const result = handler();
      if (result instanceof Promise) job.running.push(result.then(() => {}, fail));
    } catch (error) {
      fail(error);
    }
  }

  #settle(id: string): void {
    this.#pending.delete(id);
    this.#release();
  }

  #release(): void {
    const idle = this.#pending.size === 0 && this.#queries.size === 0 && this.#waiting === 0;
    if (idle && !this.#closing) this.#unref();
  }

  #exit(error: GGenError): void {
    this.#exitError = error;
    for (const job of this.#pending.values()) {
      job.reject(this.#closing ? new GGenError("CANCELLED", "the session was closed") : error);
    }
    this.#pending.clear();
    for (const query of this.#queries.values()) query.reject(error);
    this.#queries.clear();
  }

  #ref(): void {
    this.#child.ref();
    for (const stream of [this.#child.stdin, this.#child.stdout, this.#child.stderr]) {
      (stream as unknown as { ref?(): void }).ref?.();
    }
  }

  #unref(): void {
    this.#child.unref();
    for (const stream of [this.#child.stdin, this.#child.stdout, this.#child.stderr]) {
      (stream as unknown as { unref?(): void }).unref?.();
    }
  }

  get pid(): number | undefined {
    return this.#child.pid;
  }

  get stderr(): string {
    return this.#stderr();
  }
}

function isObject(value: unknown): boolean {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** The event of a line, unless it is not a JSON object. */
function parse(line: string): SessionEvent | undefined {
  try {
    const message: unknown = JSON.parse(line);
    return isObject(message) ? (message as SessionEvent) : undefined;
  } catch {
    return undefined;
  }
}

/** Why `message` cannot be read, if it lacks what its type holds. */
function unreadable(message: SessionEvent): string | undefined {
  const lacks = (key: string) => `an unreadable event: ${message.type} without ${key}`;
  switch (message.type) {
    case "ready":
    case "health":
      return isObject(message.health) ? undefined : lacks("health");
    case "status":
      return typeof message.status === "string" ? undefined : lacks("status");
    case "log":
      return isObject(message.record) ? undefined : lacks("a record");
    case "succeeded":
      return Array.isArray(message.outputs) && message.outputs.every(isObject)
        ? undefined
        : lacks("outputs");
    default:
      return undefined;
  }
}

export function fromDetail(
  detail: { code: S["ErrorCode"]; message: string; field?: string } | undefined,
  extra: { log?: S["LogRecord"][]; stderr?: string } = {},
): GGenError {
  if (typeof detail !== "object" || detail === null) {
    return new GGenError("INTERNAL", "an error event without an error", extra);
  }
  return new GGenError(detail.code, detail.message, { field: detail.field, ...extra });
}
