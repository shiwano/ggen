import { type ChildProcessWithoutNullStreams, spawn } from "node:child_process";
import { isIPv6 } from "node:net";
import { createInterface } from "node:readline";
import type { GGenBackend } from "./binary.ts";
import { GGenError } from "./errors.ts";

const STDERR_TAIL = 16 * 1024;

/** One `ggen serve` process. */
export class GGenServer implements AsyncDisposable {
  readonly backend: GGenBackend;
  /** The address it listens on. */
  readonly host: string;
  readonly port: number;
  /** The URL to pass to `GGen.open`: the loopback address when it listens on every address. */
  readonly url: string;
  /** Settles when the process exits: fulfilled after `close` or a clean exit, rejected with `PROCESS_EXITED` otherwise. */
  readonly exited: Promise<void>;
  readonly #child: ChildProcessWithoutNullStreams;
  #closing = false;

  private constructor(
    child: ChildProcessWithoutNullStreams,
    backend: GGenBackend,
    host: string,
    port: number,
    exited: Promise<void>,
  ) {
    this.#child = child;
    this.backend = backend;
    this.host = host;
    this.port = port;
    this.url = `http://${urlHost(host)}:${port}`;
    this.exited = exited.catch((error: unknown) => {
      if (!this.#closing) throw error;
    });
    this.exited.catch(() => {});
  }

  static start(
    binary: string,
    backend: GGenBackend,
    args: string[],
    env: NodeJS.ProcessEnv,
  ): Promise<GGenServer> {
    const child = spawn(binary, ["serve", ...args, "--exit-on-stdin-eof"], {
      env,
      windowsHide: true,
    });
    let stderr = "";
    child.stderr.setEncoding("utf8").on("data", (chunk: string) => {
      stderr = (stderr + chunk).slice(-STDERR_TAIL);
    });
    child.stdin.on("error", () => {});
    let settle!: { resolve(server: GGenServer): void; reject(error: unknown): void };
    const ready = new Promise<GGenServer>((resolve, reject) => (settle = { resolve, reject }));
    const exited = new Promise<void>((resolve, reject) => {
      child.once("error", (cause) => {
        settle.reject(new GGenError("PROCESS_EXITED", `${binary}: ${cause.message}`, { cause }));
      });
      child.once("close", (code, signal) => {
        if (code === 0) return resolve();
        const error = new GGenError("PROCESS_EXITED", `${binary} exited with ${signal ?? code}`, {
          stderr,
        });
        settle.reject(error);
        reject(error);
      });
    });
    exited.then(
      () => settle.reject(new GGenError("PROCESS_EXITED", `${binary} exited with 0`, { stderr })),
      () => {},
    );
    createInterface({ input: child.stdout }).once("line", (line) => {
      const event = parse(line);
      if (
        typeof event !== "object" ||
        event === null ||
        event.event !== "listening" ||
        typeof event.host !== "string" ||
        typeof event.port !== "number"
      ) {
        child.kill();
        settle.reject(new GGenError("PROCESS_EXITED", `${binary}: unexpected output: ${line}`));
        return;
      }
      settle.resolve(new GGenServer(child, backend, event.host, event.port, exited));
    });
    return ready;
  }

  /** The process ID of `ggen serve`. */
  get pid(): number | undefined {
    return this.#child.pid;
  }

  /** Cancels unfinished jobs and ends the process; a process that already failed is not an error. */
  async close(): Promise<void> {
    this.#closing = true;
    this.#child.stdin.end();
    await this.exited.catch(() => {});
  }

  [Symbol.asyncDispose](): Promise<void> {
    return this.close();
  }
}

function parse(line: string): { event?: unknown; host?: unknown; port?: unknown } | null {
  try {
    return JSON.parse(line) as { event?: unknown; host?: unknown; port?: unknown } | null;
  } catch {
    return null;
  }
}

function urlHost(host: string): string {
  if (host === "0.0.0.0") return "127.0.0.1";
  if (host === "::") return "[::1]";
  return isIPv6(host) ? `[${host}]` : host;
}
