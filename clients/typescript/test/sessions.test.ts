import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { after, before, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { GGen, GGenError, type GGenKind, type GGenOptions, type GGenServer } from "../src/index.ts";
import { binaryDir, checkOutputs, files, root, temp } from "./support.ts";

interface Job {
  kind: GGenKind;
  inputs: Record<string, unknown>;
  components?: Record<string, unknown>;
  id?: string;
}

interface Step {
  write?: Record<string, string>;
  serve?: { modelDir?: string[]; host?: string; apiKey?: string };
  open?: {
    url?: string;
    modelDir?: string[];
    device?: number;
    outputTtl?: number;
    apiKey?: string;
  };
  run?: Job;
  start?: Job;
  cancel?: Record<string, never>;
  kill?: "session" | "server";
  close?: Record<string, never>;
  closeServer?: Record<string, never>;
  waitServer?: Record<string, never>;
  expect?: {
    error?: { code: string; field?: string; stderr?: string };
    cancelled?: boolean;
    url?: string;
    outputs?: Record<string, Record<string, unknown>>;
    expires?: boolean;
  };
}

const { cases } = JSON.parse(
  await readFile(join(root, "tests/conformance/sessions.json"), "utf8"),
) as { cases: { name: string; steps: Step[] }[] };

let bin: string;

before(async () => {
  bin = await binaryDir();
});

after(() => rm(bin, { recursive: true, force: true }));

interface State {
  dir: string;
  sessions: GGen[];
  servers: GGenServer[];
  started?: { controller: AbortController; done: Promise<unknown> };
}

function substitute(value: unknown, state: State): unknown {
  if (typeof value === "string") {
    return value
      .replaceAll("{dir}", state.dir)
      .replaceAll("{url}", () => state.servers.at(-1)!.url);
  }
  if (Array.isArray(value)) return value.map((v) => substitute(v, state));
  if (value !== null && typeof value === "object") {
    const object = value as Record<string, unknown>;
    if (typeof object.$repeat === "number") return "a".repeat(object.$repeat);
    return Object.fromEntries(Object.entries(object).map(([k, v]) => [k, substitute(v, state)]));
  }
  return value;
}

async function kill(pid: number): Promise<void> {
  process.kill(pid, "SIGKILL");
  for (;;) {
    try {
      process.kill(pid, 0);
    } catch {
      return;
    }
    await delay(10);
  }
}

async function act(step: Step, state: State): Promise<unknown> {
  const { sessions, servers } = state;
  const run = ({ kind, ...options }: Job, extra: object = {}) =>
    sessions.at(-1)!.run(kind, { ...options, ...extra } as never);
  const local = {
    backend: "cpu",
    engine: "fake",
    modelDir: join(state.dir, "models"),
  } as const;
  if (step.write) {
    for (const [name, text] of Object.entries(step.write)) {
      await mkdir(dirname(join(state.dir, name)), { recursive: true });
      await writeFile(join(state.dir, name), text);
    }
  }
  if (step.serve) {
    const server = await GGen.serve({ binaryDir: bin, ...local, ...step.serve });
    servers.push(server);
    return server;
  }
  if (step.open) {
    const base = step.open.url === undefined ? local : {};
    const options = { binaryDir: bin, ...base, ...step.open } as GGenOptions;
    sessions.push(await GGen.open(options));
  }
  if (step.run) return run(step.run);
  if (step.start) {
    const controller = new AbortController();
    await new Promise<void>((running, reject) => {
      const onProgress = (p: { fraction: number | null }) => p.fraction !== null && running();
      const done = run(step.start!, { signal: controller.signal, onProgress });
      done.then(() => reject(new Error("the job ended")), reject);
      state.started = { controller, done };
    });
  }
  if (step.cancel) {
    const { controller, done } = state.started!;
    controller.abort();
    await assert.rejects(done, (error) => error === controller.signal.reason);
  }
  if (step.kill) await kill((step.kill === "server" ? servers : sessions).at(-1)!.pid!);
  if (step.close) await sessions.pop()!.close();
  if (step.closeServer) await servers.at(-1)!.close();
  if (step.waitServer) await servers.at(-1)!.exited;
  return undefined;
}

async function check(step: Step, state: State): Promise<void> {
  const expect = step.expect ?? {};
  const outcome = await act(step, state).then(
    (value) => ({ value, error: undefined }),
    (error: unknown) => ({ value: undefined, error }),
  );
  if (expect.error ?? expect.cancelled) {
    const { error } = outcome;
    assert.ok(error instanceof GGenError, `expected a GGenError, got ${String(error)}`);
    assert.equal(error.code, expect.cancelled ? "CANCELLED" : expect.error!.code, error.message);
    if (expect.error?.field !== undefined) assert.equal(error.field, expect.error.field);
    if (expect.error?.stderr !== undefined) {
      assert.match(error.stderr ?? "", new RegExp(expect.error.stderr));
    }
    return;
  }
  if (outcome.error !== undefined) throw outcome.error;
  if (expect.url !== undefined) {
    assert.match((outcome.value as GGenServer).url, new RegExp(expect.url));
  }
  const result = outcome.value as Record<string, unknown>;
  if (expect.outputs) await checkOutputs(result, expect.outputs);
  if (expect.expires) {
    const deadline = Date.now() + 30_000;
    const { request: _, ...outputs } = result;
    for (const { file } of Object.values(outputs).flatMap(files)) {
      while (existsSync(file)) {
        assert.ok(Date.now() < deadline, `${file} outlived outputTtl`);
        await delay(50);
      }
    }
  }
}

for (const c of cases) {
  test(c.name, async () => {
    const state: State = { dir: await temp("sessions"), sessions: [], servers: [] };
    try {
      for (const step of c.steps) await check(substitute(step, state) as Step, state);
    } finally {
      for (const session of state.sessions.reverse()) await session.close();
      for (const server of state.servers.reverse()) await server.close();
      await rm(state.dir, { recursive: true, force: true });
    }
  });
}
