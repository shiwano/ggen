import assert from "node:assert/strict";
import { type ChildProcess, spawn } from "node:child_process";
import { once } from "node:events";
import { createServer, type IncomingMessage, type ServerResponse } from "node:http";
import type { AddressInfo } from "node:net";
import { rm } from "node:fs/promises";
import { after, before, test } from "node:test";
import { GGen, GGenError, type GGenProvision } from "../src/index.ts";
import { binary, binaryDir, port, temp } from "./support.ts";

const KEY = "test-key";
const pods = new Map<
  string,
  { json: Record<string, unknown>; cmd: string[]; server: ChildProcess }
>();
let placeable = ["A"];
let bin: string;
let models: string;
let runpod: ReturnType<typeof createServer>;

/** The Runpod REST API, whose Pods are fake-engine servers on this machine with the Pod ID as their port. */
async function handle(req: IncomingMessage, res: ServerResponse): Promise<void> {
  const reply = (status: number, body?: unknown) => {
    res.writeHead(status, { "Content-Type": "application/json" });
    res.end(body === undefined ? undefined : JSON.stringify(body));
  };
  let text = "";
  for await (const chunk of req) text += String(chunk);
  if (req.headers.authorization !== `Bearer ${KEY}`) return reply(401, { detail: "unauthorized" });
  const id = req.url!.replace(/^\/v2\/pods\/?/, "");
  if (req.method === "GET" && id === "") {
    const list = [...pods.values()].map((pod) => pod.json);
    return reply(200, { pods: list, pagination: { nextCursor: null, hasNextPage: false } });
  }
  if (req.method === "POST") {
    const body = JSON.parse(text) as {
      name: string;
      gpu: { id: string };
      cmd: string[];
      env: Record<string, string>;
    };
    if (!placeable.includes(body.gpu.id)) return reply(400, { detail: "no capacity" });
    const args = body.cmd.map((arg, i) =>
      body.cmd[i - 1] === "--host" ? "127.0.0.1" : body.cmd[i - 1] === "--port" ? "0" : arg,
    );
    const server = spawn(
      binary,
      [...args, "--engine", "fake", "--model-dir", models, "--lease-ttl", "1"],
      {
        env: { GGEN_API_KEY: body.env.GGEN_API_KEY },
        stdio: ["ignore", "pipe", "ignore"],
      },
    );
    const json = {
      id: String(await port(server)),
      name: body.name,
      env: body.env,
      gpu: { id: body.gpu.id },
      status: "RUNNING",
      createdAt: "2026-12-13T00:00:00Z",
    };
    pods.set(json.id, { json, cmd: body.cmd, server });
    return reply(201, json);
  }
  const pod = pods.get(id);
  if (!pod) return reply(404, { detail: "pod not found" });
  if (req.method === "DELETE") {
    pod.server.kill();
    pods.delete(id);
    return reply(204);
  }
  return reply(200, pod.json);
}

before(async () => {
  [bin, models] = [await binaryDir(), await temp("models")];
  runpod = createServer((req, res) => void handle(req, res));
  runpod.listen(0, "127.0.0.1");
  await once(runpod, "listening");
  const { port } = runpod.address() as AddressInfo;
  process.env.GGEN_RUNPOD_API_URL = `http://127.0.0.1:${port}/v2`;
  process.env.GGEN_RUNPOD_PROXY_URL = "http://127.0.0.1:{id}";
  process.env.RUNPOD_API_KEY = KEY;
});

after(async () => {
  for (const pod of pods.values()) pod.server.kill();
  runpod.close();
  for (const dir of [bin, models]) await rm(dir, { recursive: true, force: true });
});

const image = { prompt: "A white ceramic teapot.", width: 256, height: 256 };

test("a session on Runpod reports its start, runs jobs and stops its Pod at close", async () => {
  placeable = ["B"];
  const progress: GGenProvision[] = [];
  const ggen = await GGen.open({
    binaryDir: bin,
    runpod: { gpu: ["A", "B"], unusedTimeout: 120 },
    onProvision: (p) => progress.push(p),
  });
  try {
    const [pod] = pods.values();
    assert.deepEqual(pod?.cmd.slice(-2), ["--exit-when-unused", "120"]);
    assert.equal(progress[0]?.status, "creating");
    assert.match(progress[0]!.name, /^[0-9a-f]{16}$/);
    assert.ok(progress.some((p) => p.status === "waiting"));
    const { image: output } = await ggen.generate("krea2/image.generate", { inputs: image });
    assert.equal(output.height, 256);
    const [listed] = await GGen.instances({ binaryDir: bin });
    assert.equal(listed?.name, progress[0]!.name);
    assert.equal(listed?.gpu, "B");
  } finally {
    await ggen.close();
  }
  assert.equal(pods.size, 0);
});

test("the Pod of a session that exits unexpectedly stops once its lease expires", async () => {
  placeable = ["A"];
  const ggen = await GGen.open({ binaryDir: bin, runpod: { gpu: "A", name: "crash" } });
  assert.equal(pods.size, 1);
  process.kill(ggen.pid!, "SIGKILL");
  await ggen.close();
  assert.equal(pods.size, 1);
  await new Promise((r) => setTimeout(r, 1500));
  const [stopped] = await GGen.stopInstances({ binaryDir: bin, names: ["crash"] });
  assert.equal(stopped?.name, "crash");
  assert.equal(pods.size, 0);
});

test("stopInstances stops the named instances not in use unless forced", async () => {
  placeable = ["A"];
  const ggen = await GGen.open({ binaryDir: bin, runpod: { gpu: "A", name: "kept" } });
  try {
    const stopped = await GGen.stopInstances({ binaryDir: bin, names: ["other"] });
    assert.deepEqual(stopped, []);
    assert.equal(pods.size, 1);
    assert.deepEqual(await GGen.stopInstances({ binaryDir: bin, names: ["kept"] }), []);
    assert.equal(pods.size, 1);
    const [instance] = await GGen.stopInstances({ binaryDir: bin, names: ["kept"], force: true });
    assert.equal(instance?.name, "kept");
    assert.equal(pods.size, 0);
  } finally {
    await ggen.close();
  }
});

test("a throwing onProvision rejects open and the Pod is stopped", async () => {
  placeable = ["A"];
  const thrown = new Error("from onProvision");
  await assert.rejects(
    GGen.open({
      binaryDir: bin,
      runpod: { gpu: "A" },
      onProvision: () => {
        throw thrown;
      },
    }),
    (e) => e === thrown,
  );
  for (let i = 0; i < 100 && pods.size > 0; i++) await new Promise((r) => setTimeout(r, 100));
  assert.equal(pods.size, 0);
});

test("a name is never read as an option", async () => {
  placeable = ["A"];
  const ggen = await GGen.open({ binaryDir: bin, runpod: { gpu: "A", name: "busy" } });
  try {
    const stopped = await GGen.stopInstances({ binaryDir: bin, names: ["--force"] });
    assert.deepEqual(stopped, []);
    assert.equal(pods.size, 1);
    const named = await GGen.open({ binaryDir: bin, runpod: { gpu: "A", name: "--force" } });
    process.kill(named.pid!, "SIGKILL");
    await named.close();
    assert.ok([...pods.values()].some((pod) => pod.json.name === "ggen-busy"));
  } finally {
    await ggen.close();
  }
});

test("Runpod failures and misplaced options are GGenErrors", async () => {
  placeable = [];
  await assert.rejects(
    GGen.open({ binaryDir: bin, runpod: { gpu: "A" } }),
    (e) => e instanceof GGenError && e.code === "PROVIDER_FAILED" && /no capacity/.test(e.message),
  );
  await assert.rejects(
    GGen.open({ binaryDir: bin, runpod: { gpu: "A", apiKey: "wrong" } }),
    (e) => e instanceof GGenError && e.code === "PROVIDER_FAILED",
  );
  await assert.rejects(
    GGen.instances({ binaryDir: bin, runpod: { apiKey: "wrong" } }),
    (e) => e instanceof GGenError && e.code === "PROVIDER_FAILED",
  );
  const invalid: [unknown, string][] = [
    [{ runpod: { gpu: "A" }, modelDir: models }, "modelDir"],
    [{ runpod: { gpu: "A" }, url: "http://x" }, "url"],
    [{ runpod: { gpu: "A", name: "Bad" } }, "runpod.name"],
    [{ runpod: { gpu: [] } }, "runpod.gpu"],
    [{ runpod: { gpu: "A", containerDisk: 0 } }, "runpod.containerDisk"],
    [{ runpod: { gpu: "A", unusedTimeout: 59 } }, "runpod.unusedTimeout"],
    [{ onProvision: () => {} }, "onProvision"],
  ];
  for (const [options, field] of invalid) {
    await assert.rejects(
      GGen.open({ binaryDir: bin, ...(options as object) }),
      (e) => e instanceof GGenError && e.code === "INPUT_INVALID" && e.field === field,
    );
  }
});
