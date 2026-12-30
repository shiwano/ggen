import { type ChildProcessWithoutNullStreams, spawn } from "node:child_process";
import { GGenError } from "./errors.ts";

const STDERR_TAIL = 16 * 1024;

/** A `ggen` process that lives until its stdin ends. */
export interface Child {
  process: ChildProcessWithoutNullStreams;
  /** The end of its stderr so far. */
  stderr(): string;
  /** Settles once the process exited, or could not start, and its output ended. */
  exited: Promise<Exit>;
}

export interface Exit {
  code: number | null;
  /** `PROCESS_EXITED` with how it ended. */
  error: GGenError;
}

export function start(binary: string, args: string[], env: NodeJS.ProcessEnv): Child {
  const child = spawn(binary, args, { env, windowsHide: true });
  let stderr = "";
  child.stderr.setEncoding("utf8").on("data", (chunk: string) => {
    stderr = (stderr + chunk).slice(-STDERR_TAIL);
  });
  child.stdin.on("error", () => {});
  let failure: GGenError | undefined;
  child.on("error", (cause) => {
    failure ??= new GGenError("PROCESS_EXITED", `${binary}: ${cause.message}`, { cause });
  });
  const exited = new Promise<Exit>((resolve) => {
    child.once("close", (code, signal) => {
      const error =
        failure ??
        new GGenError("PROCESS_EXITED", `${binary} exited with ${signal ?? code}`, { stderr });
      resolve({ code, error });
    });
  });
  return { process: child, stderr: () => stderr, exited };
}

/** The caller's environment, whose `GGEN_API_KEY` is not passed on. */
export function childEnv(): NodeJS.ProcessEnv {
  return Object.fromEntries(
    Object.entries(process.env).filter(([name]) => name.toUpperCase() !== "GGEN_API_KEY"),
  );
}
