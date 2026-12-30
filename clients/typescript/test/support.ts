import assert from "node:assert/strict";
import type { ChildProcess } from "node:child_process";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { mkdir, mkdtemp, readFile, symlink } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { platform } from "../src/binary.ts";
import {
  GGenAudio,
  GGenBeats,
  GGenCameras,
  GGenCaption,
  GGenClasses,
  GGenDetections,
  GGenEmbedding,
  GGenFaces,
  type GGenFile,
  GGenImage,
  GGenImages,
  GGenIntrinsics,
  GGenPoses,
  GGenRaster,
  GGenShots,
  GGenTracks,
  GGenTrajectories,
  GGenTranscript,
  GGenVideo,
} from "../src/index.ts";
import { SERVER_VERSION } from "../src/version.ts";

export const root = fileURLToPath(new URL("../../../", import.meta.url));
export const binary = process.env.GGEN_BIN ?? join(root, "target/debug/ggen");
export const fakeProvider = join(
  root,
  "target/debug",
  process.platform === "win32" ? "ggen-fake-provider.exe" : "ggen-fake-provider",
);

export function temp(prefix: string): Promise<string> {
  return mkdtemp(join(tmpdir(), `ggen-${prefix}-`));
}

/** A `binaryDir` whose cpu backend, and metal on Apple Silicon, link to the binary under test. */
export async function binaryDir(): Promise<string> {
  const dir = await temp("bin");
  const backends = platform() === "darwin-arm64" ? ["cpu", "metal"] : ["cpu"];
  for (const backend of backends) {
    const bin = join(dir, SERVER_VERSION, `${platform()}-${backend}`, "bin");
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

/** Whether `actual` matches `expected` as conformance cases define it. */
export function contains(actual: unknown, expected: unknown, path: string): void {
  if (expected !== null && typeof expected === "object" && !Array.isArray(expected)) {
    const object = expected as Record<string, unknown>;
    if (object.$type === "integer") {
      assert.ok(Number.isInteger(actual), `${path}: ${String(actual)} is not an integer`);
      return;
    }
    if (object.$type === "number") {
      assert.ok(typeof actual === "number", `${path}: ${String(actual)} is not a number`);
      return;
    }
    if (Array.isArray(object.$suffix)) {
      assert.ok(Array.isArray(actual), `${path}: not an array`);
      assert.deepEqual(actual.slice(-object.$suffix.length), object.$suffix, path);
      return;
    }
    assert.ok(actual !== null && typeof actual === "object", `${path}: not an object`);
    for (const [key, value] of Object.entries(object)) {
      contains((actual as Record<string, unknown>)[key], value, `${path}.${key}`);
    }
    return;
  }
  assert.deepEqual(actual, expected, path);
}

function typeOf(output: unknown): string | undefined {
  if (output instanceof GGenImages) return "images";
  if (output instanceof GGenImage) return "image";
  if (output instanceof GGenAudio) return "audio";
  if (output instanceof GGenVideo) return "video";
  if (output instanceof GGenTranscript) return "transcript";
  if (output instanceof GGenBeats) return "beats";
  if (output instanceof GGenRaster) return "raster";
  if (output instanceof GGenIntrinsics) return "intrinsics";
  if (output instanceof GGenEmbedding) return "embedding";
  if (output instanceof GGenDetections) return "detections";
  if (output instanceof GGenShots) return "shots";
  if (output instanceof GGenTracks) return "tracks";
  if (output instanceof GGenPoses) return "poses";
  if (output instanceof GGenFaces) return "faces";
  if (output instanceof GGenCaption) return "caption";
  if (output instanceof GGenClasses) return "classes";
  if (output instanceof GGenTrajectories) return "trajectories";
  if (output instanceof GGenCameras) return "cameras";
  return undefined;
}

async function checkFile(file: GGenFile): Promise<void> {
  const bytes = await readFile(file.file);
  assert.equal(bytes.length, file.size, `${file.name}: size`);
  assert.equal(
    createHash("sha256").update(bytes).digest("hex"),
    file.sha256,
    `${file.name}: sha256`,
  );
}

/** Checks that `result` holds exactly the outputs `expected` and that each file is whole. */
export async function checkOutputs(
  result: Record<string, unknown>,
  expected: Record<string, Record<string, unknown>>,
): Promise<void> {
  const { request: _, ...outputs } = result;
  assert.deepEqual(Object.keys(outputs).sort(), Object.keys(expected).sort());
  for (const [name, metadata] of Object.entries(expected)) {
    const output = outputs[name];
    const { type, ...rest } = metadata;
    assert.equal(typeOf(output), type, `${name}: type`);
    contains(output, rest, name);
    for (const file of files(output)) await checkFile(file);
  }
}

export function files(output: unknown): GGenFile[] {
  return output instanceof GGenImages ? output.items : [output as GGenFile];
}
