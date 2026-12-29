import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, before, test } from "node:test";
import {
  GGen,
  GGenAudio,
  GGenBeats,
  GGenCameras,
  GGenCaption,
  GGenClasses,
  GGenDetections,
  GGenEmbedding,
  GGenError,
  GGenFaces,
  type GGenFile,
  GGenImage,
  GGenImages,
  GGenIntrinsics,
  type GGenKind,
  type GGenLogRecord,
  GGenPoses,
  type GGenProgress,
  GGenRaster,
  GGenShots,
  GGenTracks,
  GGenTrajectories,
  GGenTranscript,
  GGenVideo,
} from "../src/index.ts";
import { binaryDir, contains, root, temp } from "./support.ts";

interface Case {
  name: string;
  kind?: string;
  fetch?: string;
  verify?: boolean;
  components?: Record<string, unknown>;
  inputs?: Record<string, unknown>;
  params?: Record<string, unknown>;
  formats?: Record<string, unknown>;
  cancel?: "onProgress";
  id?: string;
  cwd?: string;
  expect: {
    outputs?: Record<string, Record<string, unknown>>;
    transcript?: Record<string, unknown>;
    beats?: Record<string, unknown>;
    intrinsics?: Record<string, unknown>;
    embedding?: Record<string, unknown>;
    detections?: Record<string, unknown>;
    shots?: Record<string, unknown>;
    tracks?: Record<string, unknown>;
    poses?: Record<string, unknown>;
    faces?: Record<string, unknown>;
    caption?: Record<string, unknown>;
    classes?: Record<string, unknown>;
    trajectories?: Record<string, unknown>;
    cameras?: Record<string, unknown>;
    request?: unknown;
    progress?: Record<string, unknown>;
    error?: { code: string; field?: string; message?: string; log?: boolean };
    cancelled?: boolean;
  };
}

const dir = join(root, "tests/conformance");
const { cases } = JSON.parse(await readFile(join(dir, "cases.json"), "utf8")) as { cases: Case[] };

let ggen: GGen;
let dirs: string[];

before(async () => {
  dirs = [await binaryDir(), await temp("models")];
  ggen = await GGen.open({ binaryDir: dirs[0], modelDir: dirs[1], backend: "cpu", engine: "fake" });
});

after(async () => {
  await ggen.close();
  for (const d of dirs) await rm(d, { recursive: true, force: true });
});

function nest(depth: number): unknown[] {
  let nested: unknown[] = [];
  for (let i = 1; i < depth; i++) nested = [nested];
  return nested;
}

function resolveMedia(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(resolveMedia);
  if (value !== null && typeof value === "object") {
    const object = value as Record<string, unknown>;
    if (typeof object.$media === "string") return join(dir, "media", object.$media);
    if (typeof object.$relative === "string") return object.$relative;
    if (typeof object.$nested === "number") return nest(object.$nested);
    return Object.fromEntries(Object.entries(object).map(([k, v]) => [k, resolveMedia(v)]));
  }
  return value;
}

async function runCase(c: Case, options: Record<string, unknown>): Promise<unknown> {
  const cwd = process.cwd();
  if (c.cwd !== undefined) process.chdir(join(dir, c.cwd));
  try {
    return await ggen.run(c.kind as GGenKind, options as never);
  } finally {
    process.chdir(cwd);
  }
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

for (const c of cases) {
  test(c.name, async () => {
    const progress: GGenProgress[] = [];
    const logged: GGenLogRecord[] = [];
    const onLog = (record: GGenLogRecord) => logged.push(record);
    const controller = new AbortController();
    const onProgress = (p: GGenProgress) => {
      progress.push(p);
      if (c.cancel === "onProgress" && p.fraction !== null)
        controller.abort(new Error("cancelled"));
    };
    const run = c.fetch
      ? ggen.fetch(c.fetch as GGenKind, {
          components: c.components as never,
          verify: c.verify,
          onProgress,
          onLog,
          signal: controller.signal,
        })
      : runCase(c, {
          inputs: resolveMedia(c.inputs) as never,
          params: c.params as never,
          formats: c.formats as never,
          id: c.id,
          onProgress,
          onLog,
          signal: controller.signal,
        });
    const { expect } = c;
    if (expect.error || expect.cancelled) {
      const error = await run.then(
        () => assert.fail("expected a failure"),
        (e: unknown) => e,
      );
      if (expect.cancelled) {
        assert.equal(error, controller.signal.reason);
        return;
      }
      assert.ok(error instanceof GGenError, String(error));
      assert.equal(error.code, expect.error!.code);
      if (expect.error!.field !== undefined) assert.equal(error.field, expect.error!.field);
      if (expect.error!.message !== undefined) assert.equal(error.message, expect.error!.message);
      if (expect.error!.log) {
        assert.ok(error.log?.length, "log");
        assert.deepEqual(logged, error.log);
      }
      return;
    }
    const result = (await run) as Record<string, unknown> | undefined;
    if (expect.outputs) {
      const { request: _, ...outputs } = result!;
      assert.deepEqual(Object.keys(outputs).sort(), Object.keys(expect.outputs).sort());
      for (const [name, metadata] of Object.entries(expect.outputs)) {
        const output = outputs[name];
        const { type, ...rest } = metadata;
        assert.equal(typeOf(output), type, `${name}: type`);
        contains(output, rest, name);
        for (const file of output instanceof GGenImages ? output.items : [output as GGenFile]) {
          await checkFile(file);
        }
      }
    }
    if (expect.transcript) {
      const output = result!.transcript;
      assert.ok(output instanceof GGenTranscript, "transcript: type");
      contains(await output.read(), expect.transcript, "transcript");
    }
    if (expect.beats) {
      const output = result!.beats;
      assert.ok(output instanceof GGenBeats, "beats: type");
      contains(await output.read(), expect.beats, "beats");
    }
    if (expect.intrinsics) {
      const output = result!.intrinsics;
      assert.ok(output instanceof GGenIntrinsics, "intrinsics: type");
      contains(await output.read(), expect.intrinsics, "intrinsics");
    }
    if (expect.embedding) {
      const output = result!.embedding;
      assert.ok(output instanceof GGenEmbedding, "embedding: type");
      contains(await output.read(), expect.embedding, "embedding");
    }
    if (expect.detections) {
      const output = result!.detections;
      assert.ok(output instanceof GGenDetections, "detections: type");
      contains(await output.read(), expect.detections, "detections");
    }
    if (expect.shots) {
      const output = result!.shots;
      assert.ok(output instanceof GGenShots, "shots: type");
      contains(await output.read(), expect.shots, "shots");
    }
    if (expect.tracks) {
      const output = result!.tracks;
      assert.ok(output instanceof GGenTracks, "tracks: type");
      contains(await output.read(), expect.tracks, "tracks");
    }
    if (expect.poses) {
      const output = result!.poses;
      assert.ok(output instanceof GGenPoses, "poses: type");
      contains(await output.read(), expect.poses, "poses");
    }
    if (expect.faces) {
      const output = result!.faces;
      assert.ok(output instanceof GGenFaces, "faces: type");
      contains(await output.read(), expect.faces, "faces");
    }
    if (expect.caption) {
      const output = result!.caption;
      assert.ok(output instanceof GGenCaption, "caption: type");
      contains(await output.read(), expect.caption, "caption");
    }
    if (expect.classes) {
      const output = result!.classes;
      assert.ok(output instanceof GGenClasses, "classes: type");
      contains(await output.read(), expect.classes, "classes");
    }
    if (expect.trajectories) {
      const output = result!.trajectories;
      assert.ok(output instanceof GGenTrajectories, "trajectories: type");
      contains(await output.read(), expect.trajectories, "trajectories");
    }
    if (expect.cameras) {
      const output = result!.cameras;
      assert.ok(output instanceof GGenCameras, "cameras: type");
      contains(await output.read(), expect.cameras, "cameras");
    }
    if (expect.request) contains(result!.request, expect.request, "request");
    if (expect.progress) {
      assert.ok(
        progress.some((p) => {
          try {
            contains(p, expect.progress, "progress");
            return true;
          } catch {
            return false;
          }
        }),
        `no progress matches ${JSON.stringify(expect.progress)}`,
      );
    }
  });
}
