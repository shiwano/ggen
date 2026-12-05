import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { readFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { after, before, test } from "node:test";
import { GGenClient, GGenError, isTerminal, type Job, uploadId } from "../src/index.ts";
import { binary, root, temp } from "./support.ts";

let models: string;
let server: ReturnType<typeof spawn>;
let client: GGenClient;

before(async () => {
  models = await temp("client");
  server = spawn(
    binary,
    [
      "serve",
      "--engine",
      "fake",
      "--exit-on-stdin-eof",
      "--api-key-env",
      "KEY",
      "--model-dir",
      models,
    ],
    { env: { ...process.env, KEY: "secret" }, stdio: ["pipe", "pipe", "inherit"] },
  );
  const [line] = (await once(createInterface({ input: server.stdout! }), "line")) as [string];
  const { port } = JSON.parse(line) as { port: number };
  client = new GGenClient({ baseUrl: `http://127.0.0.1:${port}`, apiKey: "secret" });
});

after(async () => {
  const exited = once(server, "exit");
  server.stdin!.end();
  await exited;
  await rm(models, { recursive: true, force: true });
});

async function finish(id: string, job: Job): Promise<Job> {
  while (!isTerminal(job.status))
    job = await client.getJob(id, { since: job.revision, waitMs: 1000 });
  return job;
}

test("a job runs and its output and log can be read", async () => {
  assert.equal((await client.health()).status, "ready");
  assert.ok((await client.operations()).some((o) => o.kind === "krea2/image.generate"));
  const request = {
    kind: "krea2/image.generate" as const,
    inputs: { prompt: "A white ceramic teapot.", width: 256, height: 256 },
    params: { seed: 1, steps: 2 },
  };
  const { job, created } = await client.submitJob("teapot", request);
  assert.ok(created);
  assert.equal((await client.submitJob("teapot", request)).created, false);
  const done = await finish("teapot", job);
  assert.equal(done.status, "succeeded");
  const stream = await client.getJobOutput("teapot", "image");
  const bytes = new Uint8Array(await new Response(stream).arrayBuffer());
  assert.equal(await uploadId(bytes), `sha256:${(done.outputs![0] as { sha256: string }).sha256}`);
  const log = await client.getJobLog("teapot");
  assert.equal(log.nextOffset, done.logCount);
  assert.equal(log.records.length, done.logCount);
  assert.deepEqual((await client.getJobLog("teapot", { offset: log.nextOffset })).records, []);
  await client.deleteJob("teapot");
});

test("uploads are stored by digest", async () => {
  const wav = await readFile(join(root, "tests/conformance/media/voice.wav"));
  const id = await uploadId(wav);
  assert.equal(await client.hasUpload(id), false);
  assert.equal((await client.putUpload(wav, "audio/wav")).upload, id);
  assert.ok(await client.hasUpload(id));
  assert.ok((await client.listUploads()).some((upload) => upload.upload === id));
  await client.deleteUpload(id);
  assert.equal(await client.hasUpload(id), false);
});

test("errors carry code, field and status", async () => {
  const missing = await client.getJob("nope").catch((e: unknown) => e);
  assert.ok(missing instanceof GGenError);
  assert.deepEqual([missing.code, missing.status], ["NOT_FOUND", 404]);
  const invalid = await client
    .submitJob("bad", {
      kind: "krea2/image.generate",
      inputs: { prompt: "x", width: 1, height: 256 },
      params: {},
    })
    .catch((e: unknown) => e);
  assert.ok(invalid instanceof GGenError);
  assert.deepEqual(
    [invalid.code, invalid.field, invalid.status],
    ["INPUT_INVALID", "inputs.width", 422],
  );
  const denied = await new GGenClient({ baseUrl: client.baseUrl })
    .health()
    .catch((e: unknown) => e);
  assert.equal((denied as GGenError).code, "UNAUTHORIZED");
});
