import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { readFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { after, before, test } from "node:test";
import { GGen, GGenError, type GGenKind, type GGenOptions } from "../src/index.ts";
import { binary, binaryDir, contains, fakeProvider, root, stop, temp } from "./support.ts";

interface Step {
  fake?: Record<string, unknown>;
  open?: {
    gpu: string | string[];
    name?: string;
    containerDisk?: number;
    unusedTimeout?: number;
    apiKey?: string;
    hfToken?: string;
    civitaiToken?: string;
    ggenApiKey?: string;
  };
  connect?: { name: string; ggenApiKey?: string };
  generate?: { kind: string; inputs: Record<string, unknown> };
  close?: Record<string, never>;
  instances?: { apiKey?: string };
  stop?: { names?: string[]; force?: boolean; apiKey?: string };
  expect?: {
    error?: { code: string; message?: string };
    provision?: string[];
    outputs?: Record<string, unknown>;
    instances?: unknown[];
    stopped?: unknown[];
    created?: unknown[];
    pods?: unknown[];
  };
}

const KEY = "conformance-key";
const { cases } = JSON.parse(
  await readFile(join(root, "tests/conformance/runpod.json"), "utf8"),
) as { cases: { name: string; steps: Step[] }[] };

let bin: string;
let models: string;

before(async () => {
  [bin, models] = [await binaryDir(), await temp("models")];
});

after(async () => {
  for (const dir of [bin, models]) await rm(dir, { recursive: true, force: true });
});

/** Starts `ggen-fake-provider runpod` and points `ggen` at it until `close`. */
async function fakeRunpod() {
  const child = spawn(
    fakeProvider,
    ["runpod", "--ggen", binary, "--api-key", KEY, "--lease-ttl", "1"],
    { stdio: ["pipe", "pipe", "inherit"] },
  );
  const { value } = await createInterface({ input: child.stdout })[Symbol.asyncIterator]().next();
  const started = JSON.parse(value as string) as { env: Record<string, string>; control: string };
  Object.assign(process.env, started.env, { RUNPOD_API_KEY: KEY });
  const call = async (method: string, path: string, body?: unknown): Promise<unknown> => {
    const init: RequestInit = { method };
    if (body !== undefined) init.body = JSON.stringify(body);
    const response = await fetch(`${started.control}/${path}`, init);
    assert.equal(response.status, 200, await response.clone().text());
    return response.json();
  };
  return {
    call,
    pods: () => call("GET", "instances") as Promise<{ name: string }[]>,
    close: () => stop(child),
  };
}

function containsAll(actual: unknown, expected: unknown[], path: string): void {
  assert.ok(Array.isArray(actual), `${path}: not an array`);
  assert.equal(actual.length, expected.length, `${path}: ${JSON.stringify(actual)}`);
  expected.forEach((item, i) => contains(actual[i], item, `${path}[${i}]`));
}

async function step(
  s: Step,
  sessions: GGen[],
  fake: Awaited<ReturnType<typeof fakeRunpod>>,
): Promise<Record<string, unknown>> {
  if (s.fake) {
    await fake.call("PATCH", "state", s.fake);
    return {};
  }
  if (s.open) {
    const { hfToken, civitaiToken, ggenApiKey, ...runpod } = s.open;
    const provision: string[] = [];
    const ggen = await GGen.open({
      binaryDir: bin,
      runpod,
      apiKey: ggenApiKey,
      hfToken,
      civitaiToken,
      onProvision: ({ status }) => {
        if (provision.at(-1) !== status) provision.push(status);
      },
    });
    sessions.push(ggen);
    return { provision };
  }
  if (s.connect) {
    const instances = await GGen.instances({ binaryDir: bin });
    const instance = instances.find(({ name }) => name === s.connect!.name);
    assert.ok(instance, `no instance named ${s.connect.name}`);
    const ggen = await GGen.open({
      binaryDir: bin,
      url: instance.url,
      apiKey: s.connect.ggenApiKey,
    });
    sessions.push(ggen);
    return {};
  }
  if (s.generate) {
    const outputs = await sessions.at(-1)!.generate(s.generate.kind as GGenKind, {
      inputs: s.generate.inputs as never,
    });
    return { outputs };
  }
  if (s.close) {
    await sessions.pop()!.close();
    return {};
  }
  if (s.instances) {
    const { apiKey } = s.instances;
    return { instances: await GGen.instances({ binaryDir: bin, runpod: { apiKey } }) };
  }
  if (s.stop) {
    const { names, force, apiKey } = s.stop;
    const stopped = await GGen.stopInstances({ binaryDir: bin, names, force, runpod: { apiKey } });
    return { stopped };
  }
  throw new Error(`no action in ${JSON.stringify(s)}`);
}

for (const c of cases) {
  test(c.name, async () => {
    const fake = await fakeRunpod();
    const sessions: GGen[] = [];
    try {
      for (const [i, s] of c.steps.entries()) {
        const at = `step ${i}`;
        const expect = s.expect ?? {};
        const result = await step(s, sessions, fake).then(
          (value) => {
            assert.equal(expect.error, undefined, `${at}: expected a failure`);
            return value;
          },
          (error: unknown) => {
            if (!expect.error) throw error;
            assert.ok(error instanceof GGenError, String(error));
            assert.equal(error.code, expect.error.code, `${at}: ${error.message}`);
            if (expect.error.message !== undefined) {
              assert.match(error.message, new RegExp(expect.error.message));
            }
            return {} as Record<string, unknown>;
          },
        );
        if (expect.provision) assert.deepEqual(result.provision, expect.provision, at);
        if (expect.outputs) contains(result.outputs, expect.outputs, `${at}.outputs`);
        if (expect.instances) containsAll(result.instances, expect.instances, `${at}.instances`);
        if (expect.stopped) containsAll(result.stopped, expect.stopped, `${at}.stopped`);
        if (expect.created) {
          containsAll(await fake.call("GET", "created"), expect.created, `${at}.created`);
        }
        if (expect.pods) containsAll(await fake.pods(), expect.pods, `${at}.pods`);
      }
    } finally {
      for (const ggen of sessions.reverse()) await ggen.close();
      await fake.close();
    }
  });
}

test("the Pod of a session that exits unexpectedly stops once its lease expires", async () => {
  const fake = await fakeRunpod();
  try {
    await fake.call("PATCH", "state", { placeable: ["A"] });
    const ggen = await GGen.open({ binaryDir: bin, runpod: { gpu: "A", name: "crash" } });
    process.kill(ggen.pid!, "SIGKILL");
    await ggen.close();
    assert.equal((await fake.pods()).length, 1);
    await new Promise((r) => setTimeout(r, 1500));
    const [stopped] = await GGen.stopInstances({ binaryDir: bin, names: ["crash"] });
    assert.equal(stopped?.name, "crash");
    assert.deepEqual(await fake.pods(), []);
  } finally {
    await fake.close();
  }
});

test("a throwing onProvision rejects open and the Pod is stopped", async () => {
  const fake = await fakeRunpod();
  try {
    await fake.call("PATCH", "state", { placeable: ["A"] });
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
    const created = () => fake.call("GET", "created") as Promise<unknown[]>;
    for (let i = 0; i < 100 && (await created()).length === 0; i++) {
      await new Promise((r) => setTimeout(r, 100));
    }
    for (let i = 0; i < 100 && (await fake.pods()).length > 0; i++) {
      await new Promise((r) => setTimeout(r, 100));
    }
    assert.deepEqual(await fake.pods(), []);
  } finally {
    await fake.close();
  }
});

test("options of another mode or out of range are INPUT_INVALID on their field", async () => {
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
      GGen.open({ binaryDir: bin, ...(options as GGenOptions) }),
      (e) => e instanceof GGenError && e.code === "INPUT_INVALID" && e.field === field,
    );
  }
});
