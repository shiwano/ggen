import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, before, test } from "node:test";
import {
  GGen,
  GGenAudio,
  GGenError,
  type GGenFile,
  GGenImage,
  GGenImages,
  type GGenKind,
  type GGenLogRecord,
  type GGenProgress,
  GGenVideo,
} from "../src/index.ts";
import { binaryDir, root, temp } from "./support.ts";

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
  expect: {
    outputs?: Record<string, Record<string, unknown>>;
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
    if (typeof object.$nested === "number") return nest(object.$nested);
    return Object.fromEntries(Object.entries(object).map(([k, v]) => [k, resolveMedia(v)]));
  }
  return value;
}

function contains(actual: unknown, expected: unknown, path: string): void {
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
      : ggen.generate(c.kind as GGenKind, {
          inputs: resolveMedia(c.inputs) as never,
          params: c.params as never,
          formats: c.formats as never,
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
