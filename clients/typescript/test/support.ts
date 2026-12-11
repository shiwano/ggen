import type { ChildProcess } from "node:child_process";
import { once } from "node:events";
import { mkdir, mkdtemp, symlink } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { platform, serverVersion } from "../src/binary.ts";

export const root = fileURLToPath(new URL("../../../", import.meta.url));
export const binary = process.env.GGEN_BIN ?? join(root, "target/debug/ggen");

export function temp(prefix: string): Promise<string> {
  return mkdtemp(join(tmpdir(), `ggen-${prefix}-`));
}

/** A `binaryDir` whose cpu backend, and metal on Apple Silicon, link to the binary under test. */
export async function binaryDir(): Promise<string> {
  const dir = await temp("bin");
  const backends = platform() === "darwin-arm64" ? ["cpu", "metal"] : ["cpu"];
  for (const backend of backends) {
    const bin = join(dir, serverVersion(), `${platform()}-${backend}`, "bin");
    await mkdir(bin, { recursive: true });
    await symlink(binary, join(bin, process.platform === "win32" ? "ggen.exe" : "ggen"));
  }
  return dir;
}

export function port(server: ChildProcess): Promise<number> {
  return new Promise((resolve, reject) => {
    createInterface({ input: server.stdout! }).once("line", (line) => {
      try {
        resolve((JSON.parse(line) as { port: number }).port);
      } catch (error) {
        reject(error);
      }
    });
    server.once("error", reject);
    server.once("exit", (code, signal) =>
      reject(new Error(`${binary} exited with ${signal ?? code}`)),
    );
  });
}

/** Ends a `--exit-on-stdin-eof` child and waits for it to exit. */
export async function stop(server: ChildProcess): Promise<void> {
  if (server.exitCode !== null || server.signalCode !== null) return;
  const exited = once(server, "exit");
  server.stdin!.end();
  await exited;
}
