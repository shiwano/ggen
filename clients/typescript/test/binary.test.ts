import assert from "node:assert/strict";
import { createHash, randomBytes } from "node:crypto";
import { once } from "node:events";
import { mkdir, readFile, readdir, rm, stat, utimes, writeFile } from "node:fs/promises";
import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { dirname, join, normalize } from "node:path";
import { after, before, test } from "node:test";
import { deflateRawSync } from "node:zlib";
import { GGen, GGenError } from "../src/index.ts";
import { defaultBinaryDir, type Manifest, platform } from "../src/binary.ts";
import { listDevices, resolveBinary, withBinary } from "../src/resolver.ts";
import { SERVER_VERSION } from "../src/version.ts";
import { bundle } from "../src/ggen.ts";
import { binaryDir as runnerDir, root, temp } from "./support.ts";

type Binary = {
  devices?: string[];
  version?: string;
  exit?: number;
  probe?: boolean;
  print?: string;
  session?: { start: object[]; reply?: object[][] };
};
type Archive = Record<string, string | { text: string } | { random: number }>;
type Entry =
  | string
  | { archive: string; sha256: string }
  | { status: number }
  | { stalled: string };
type ManifestSpec = { version?: string; archives: Record<string, Entry>; probe?: string };

interface Step {
  release?: ManifestSpec | { status: number };
  save?: ManifestSpec;
  write?: Record<string, string>;
  remove?: string;
  age?: Record<string, number>;
  resolve?: {
    backend?: "cpu" | "cuda" | "rocm" | "vulkan" | "metal" | "auto";
    download?: boolean;
    pruneBinaries?: boolean;
    idleTimeout?: number;
    throw?: boolean;
  };
  listDevices?: { download?: boolean; throw?: boolean };
  open?: { backend: "cpu" };
  instances?: Record<string, never>;
  run?: { kind: "stable_audio/audio.generate"; inputs: { prompt: string }; id: string };
  bundle?: {
    models?: (
      | "krea2/image.generate"
      | { kind: "krea2/image.generate"; components?: Record<string, never> }
    )[];
    platform?: "linux-x86_64";
    backends?: "cpu"[];
    verify?: boolean;
  };
  defaultBinaryDir?: { env: Record<string, string | null> };
  expect?: {
    error?: { code: string; message?: string };
    thrown?: boolean;
    backend?: string;
    path?: string;
    devices?: string[];
    files?: Record<string, string>;
    downloaded?: string;
    throttled?: boolean;
    requests?: string[];
    entries?: Record<string, string[]>;
    saved?: ManifestSpec;
  };
}

const fixtures = JSON.parse(
  await readFile(join(root, "tests/conformance/binaries.json"), "utf8"),
) as {
  binaries: Record<string, Binary>;
  archives: Record<string, Archive>;
  cases: { name: string; skip?: string[]; steps: Step[] }[];
};

function zip(entries: [name: string, data: string, mode: number][]): Buffer {
  const locals: Buffer[] = [];
  const central: Buffer[] = [];
  let offset = 0;
  for (const [name, data, mode] of entries) {
    const body = deflateRawSync(data);
    const nameBytes = Buffer.from(name);
    const local = Buffer.alloc(30);
    local.writeUInt32LE(0x04034b50, 0);
    local.writeUInt16LE(8, 8);
    local.writeUInt32LE(body.length, 18);
    local.writeUInt32LE(Buffer.byteLength(data), 22);
    local.writeUInt16LE(nameBytes.length, 26);
    const header = Buffer.alloc(46);
    header.writeUInt32LE(0x02014b50, 0);
    header.writeUInt16LE(0x0314, 4);
    header.writeUInt16LE(8, 10);
    header.writeUInt32LE(body.length, 20);
    header.writeUInt32LE(Buffer.byteLength(data), 24);
    header.writeUInt16LE(nameBytes.length, 28);
    header.writeUInt32LE(((0o100000 | mode) << 16) >>> 0, 38);
    header.writeUInt32LE(offset, 42);
    locals.push(local, nameBytes, body);
    central.push(header, nameBytes);
    offset += 30 + nameBytes.length + body.length;
  }
  const directory = Buffer.concat(central);
  const end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0);
  end.writeUInt16LE(entries.length, 8);
  end.writeUInt16LE(entries.length, 10);
  end.writeUInt32LE(directory.length, 12);
  end.writeUInt32LE(offset, 16);
  return Buffer.concat([...locals, directory, end]);
}

function shellQuote(text: string): string {
  return `'${text.replaceAll("'", `'\\''`)}'`;
}

function script({
  devices = [],
  version = SERVER_VERSION,
  exit,
  probe,
  print,
  session,
}: Binary): string {
  const lines = ["#!/bin/sh"];
  if (probe) lines.push("[ $# -eq 0 ] || exit 2");
  if (exit !== undefined) lines.push(`exit ${exit}`);
  const list = devices.map((backend) => ({ backend, index: 0, name: backend, memoryTotal: 1 }));
  lines.push(`[ "$1" = --version ] && { echo "ggen ${version}"; exit; }`);
  if (print !== undefined) {
    lines.push(`echo ${shellQuote(print)}`);
  } else if (session) {
    lines.push('[ "$1" = session ] || exit 2');
    for (const line of session.start)
      lines.push(`printf '%s\\n' ${shellQuote(JSON.stringify(line))}`);
    for (const answer of session.reply ?? []) {
      lines.push("read -r line");
      for (const line of answer) lines.push(`printf '%s\\n' ${shellQuote(JSON.stringify(line))}`);
    }
  } else {
    lines.push(`echo '${JSON.stringify({ devices: list })}'`);
  }
  return `${lines.join("\n")}\n`;
}

const files = new Map<string, Buffer>();
for (const [name, binary] of Object.entries(fixtures.binaries)) {
  files.set(`/binaries/${name}`, Buffer.from(script(binary)));
}
for (const [name, archive] of Object.entries(fixtures.archives)) {
  const entries = Object.entries(archive).map(([path, file]): [string, string, number] =>
    typeof file === "string"
      ? [path, script(fixtures.binaries[file]!), 0o755]
      : "text" in file
        ? [path, file.text, 0o644]
        : [
            path,
            randomBytes(Math.ceil(file.random / 2))
              .toString("hex")
              .slice(0, file.random),
            0o644,
          ],
  );
  files.set(`/archives/${name}.zip`, zip(entries));
}

let server: Server;
let base: string;
let release: { body?: string; status: number } = { status: 404 };
let requests: string[] = [];
let runner: string;

before(async () => {
  runner = await runnerDir();
  server = createServer((req, res) => {
    const url = req.url!;
    requests.push(url);
    if (url === `/v${SERVER_VERSION}/manifest.json`) {
      res.writeHead(release.status).end(release.body);
      return;
    }
    const stalled = /^\/stalled(\/.*)$/.exec(url)?.[1];
    if (stalled) {
      const body = files.get(`/archives${stalled}`)!;
      res.writeHead(200, { "content-length": body.length });
      res.write(body.subarray(0, body.length / 2));
      return;
    }
    const status = /^\/status\/(\d+)$/.exec(url)?.[1];
    const body = files.get(url);
    res.writeHead(status ? Number(status) : body ? 200 : 404).end(body);
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  base = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
});

after(async () => {
  server.close();
  server.closeAllConnections();
  await rm(runner, { recursive: true, force: true });
});

function entry(spec: Entry, path: (name: string) => string): Manifest["archives"][string] {
  if (typeof spec === "object" && "status" in spec) {
    return { url: `${base}/status/${spec.status}`, sha256: "0".repeat(64), size: 1 };
  }
  const stalled = typeof spec === "object" && "stalled" in spec;
  const name = typeof spec === "string" ? spec : stalled ? spec.stalled : spec.archive;
  const body = files.get(path(name))!;
  return {
    url: base + (stalled ? `/stalled/${name}.zip` : path(name)),
    sha256:
      typeof spec === "object" && "sha256" in spec
        ? spec.sha256
        : createHash("sha256").update(body).digest("hex"),
    size: body.length,
  };
}

function manifest(spec: ManifestSpec): Manifest {
  const archives: Manifest["archives"] = {};
  for (const [backend, archive] of Object.entries(spec.archives)) {
    archives[`${platform()}-${backend}`] = entry(archive, (name) => `/archives/${name}.zip`);
  }
  const result: Manifest = { version: spec.version ?? SERVER_VERSION, archives };
  if (spec.probe) {
    result.probes = { [platform()]: entry(spec.probe, (name) => `/binaries/${name}`) };
  }
  return result;
}

function substitute<T>(value: T, binaryDir: string): T {
  if (typeof value === "string") {
    return value
      .replaceAll("{platform}", platform())
      .replaceAll("{version}", SERVER_VERSION)
      .replaceAll("{binaryDir}", binaryDir) as T;
  }
  if (Array.isArray(value)) return value.map((v: unknown) => substitute(v, binaryDir)) as T;
  if (value !== null && typeof value === "object") {
    return Object.fromEntries(
      Object.entries(value).map(([k, v]) => [substitute(k, binaryDir), substitute(v, binaryDir)]),
    ) as T;
  }
  return value;
}

async function withEnv<T>(env: Record<string, string | null>, f: () => T): Promise<T> {
  const saved = { ...process.env };
  try {
    for (const [name, value] of Object.entries(env)) {
      if (value === null) delete process.env[name];
      else process.env[name] = value;
    }
    return f();
  } finally {
    process.env = saved;
  }
}

async function run(step: Step, binaryDir: string, sessions: GGen[]): Promise<void> {
  if (step.release) {
    release =
      "status" in step.release
        ? { status: step.release.status }
        : { status: 200, body: JSON.stringify(manifest(step.release)) };
  }
  const versionDir = join(binaryDir, SERVER_VERSION);
  if (step.save) {
    await mkdir(versionDir, { recursive: true });
    await writeFile(join(versionDir, "manifest.json"), JSON.stringify(manifest(step.save)));
  }
  for (const [path, text] of Object.entries(step.write ?? {})) {
    await mkdir(dirname(join(binaryDir, path)), { recursive: true });
    await writeFile(join(binaryDir, path), text);
  }
  if (step.remove) await rm(join(binaryDir, step.remove), { recursive: true, force: true });
  for (const [path, seconds] of Object.entries(step.age ?? {})) {
    const at = Date.now() / 1000 - seconds;
    await utimes(join(binaryDir, path), at, at);
  }

  requests = [];
  const reports: { completed: number; total: number; at: number }[] = [];
  const thrown = new GGenError("INTERNAL", "thrown by onDownload");
  const throws = step.resolve?.throw ?? step.listDevices?.throw ?? false;
  const options = {
    binaryDir,
    releases: base,
    onDownload: (p: { completed: number; total: number }) => {
      if (throws) throw thrown;
      reports.push({ ...p, at: performance.now() });
    },
  };
  let call: Promise<unknown> | undefined;
  if (step.resolve) {
    const { throw: _, ...resolve } = step.resolve;
    call = resolveBinary({ ...options, ...resolve });
  }
  if (step.listDevices) {
    const { throw: _, ...list } = step.listDevices;
    call = listDevices({ ...options, ...list });
  }
  if (step.open) {
    const { backend } = step.open;
    call = resolveBinary({ ...options, backend })
      .then(() => GGen.open({ binaryDir, backend }))
      .then((session) => sessions.push(session));
  }
  if (step.instances) call = GGen.instances({ binaryDir });
  if (step.run) {
    const { kind, inputs, id } = step.run;
    call = sessions.at(-1)!.run(kind, { inputs, id });
  }
  if (step.bundle) {
    const models = await temp("models");
    const target = step.bundle.backends ? { binaryDir } : {};
    call = bundle(
      { ...step.bundle, ...target, modelDir: models },
      { binaryDir: runner, backend: "cpu", releases: base, engine: "fake" },
    ).finally(() => rm(models, { recursive: true, force: true }));
  }
  if (step.defaultBinaryDir) {
    const { env } = step.defaultBinaryDir;
    call = withEnv(env, () => ({ path: defaultBinaryDir() }));
  }
  const outcome: { value?: unknown; error?: unknown } = call
    ? await call.then(
        (value) => ({ value }),
        (error: unknown) => ({ error }),
      )
    : {};
  const expect = step.expect ?? {};
  if (expect.thrown) {
    assert.equal(outcome.error, thrown);
  } else if (expect.error) {
    assert.ok(
      outcome.error instanceof GGenError,
      `expected a GGenError, got ${String(outcome.error ?? "success")}`,
    );
    assert.equal(outcome.error.code, expect.error.code);
    if (expect.error.message) assert.match(outcome.error.message, new RegExp(expect.error.message));
  } else if (outcome.error) {
    throw outcome.error;
  }
  const value = outcome.value as { backend?: string; path?: string } | { backend: string }[];
  if (expect.backend !== undefined)
    assert.equal((value as { backend: string }).backend, expect.backend);
  if (expect.path !== undefined) {
    const { path } = value as { path: string };
    assert.equal(normalize(path), normalize(expect.path));
    if (step.resolve && process.platform !== "win32") assert.ok((await stat(path)).mode & 0o111);
  }
  if (expect.devices) {
    assert.deepEqual(
      value,
      expect.devices.map((backend) => ({ backend, index: 0, name: backend, memoryTotal: 1 })),
    );
  }
  for (const [path, text] of Object.entries(expect.files ?? {})) {
    assert.equal(await readFile(join(binaryDir, path), "utf8"), text, path);
  }
  if (expect.downloaded) {
    const size = files.get(`/archives/${expect.downloaded}.zip`)!.length;
    const downloaded = reports.at(-1);
    assert.deepEqual(downloaded && { completed: downloaded.completed, total: downloaded.total }, {
      completed: size,
      total: size,
    });
  }
  if (expect.throttled) {
    assert.ok(
      reports[0] && reports[0].completed < reports[0].total,
      "the first report precedes the end",
    );
    for (let i = 1; i < reports.length - 1; i++) {
      const gap = reports[i]!.at - reports[i - 1]!.at;
      assert.ok(gap >= 250, `report ${i} came ${gap} ms after the one before`);
    }
  }
  if (expect.requests) assert.deepEqual(requests, expect.requests);
  for (const [dir, entries] of Object.entries(expect.entries ?? {})) {
    const actual = await readdir(join(binaryDir, dir)).catch(() => []);
    assert.deepEqual(actual.sort(), [...entries].sort(), dir);
  }
  if (expect.saved) {
    const saved: unknown = JSON.parse(await readFile(join(versionDir, "manifest.json"), "utf8"));
    assert.deepEqual(saved, manifest(expect.saved));
  }
}

for (const c of fixtures.cases) {
  const skip = c.skip?.some((prefix) => platform().startsWith(prefix)) ?? false;
  test(c.name, { skip }, async () => {
    const dir = await temp("binaries");
    release = { status: 404 };
    const sessions: GGen[] = [];
    try {
      for (const step of c.steps) await run(substitute(step, dir), dir, sessions);
    } finally {
      for (const session of sessions.reverse()) await session.close();
      await rm(dir, { recursive: true, force: true });
    }
  });
}

test("the package runs the server of this tree and shares its major and minor", async () => {
  const cargo = await readFile(join(root, "Cargo.toml"), "utf8");
  assert.equal(SERVER_VERSION, /^\[package\][^[]*?^version = "([^"]+)"/m.exec(cargo)?.[1]);
  const pkg = JSON.parse(await readFile(new URL("../package.json", import.meta.url), "utf8")) as {
    version: string;
  };
  const [major, minor, patch] = pkg.version.split(".").map(Number);
  const [serverMajor, serverMinor, serverPatch] = SERVER_VERSION.split(".").map(Number);
  assert.deepEqual([major, minor], [serverMajor, serverMinor]);
  assert.ok(patch! >= serverPatch!);
});

test("the package reads no file of its own at run time", async () => {
  const dir = new URL("../src/", import.meta.url);
  for (const name of await readdir(dir)) {
    const source = await readFile(new URL(name, dir), "utf8");
    assert.ok(!source.includes("import.meta.url"), name);
  }
});

test(
  "auto does not fall through to another backend when the chosen one fails to start",
  { skip: process.platform === "win32" || platform() === "darwin-arm64" },
  async () => {
    const dir = await temp("start");
    try {
      release = {
        status: 200,
        body: JSON.stringify(manifest({ archives: { cpu: "cuda-cpu", cuda: "none" } })),
      };
      const tried: string[] = [];
      const error = await withBinary(
        { binaryDir: dir, backend: "auto", releases: base },
        async ({ backend }) => {
          tried.push(backend);
          throw new GGenError("PROCESS_EXITED", "no driver");
        },
      ).then(
        () => assert.fail("expected a rejection"),
        (e: unknown) => e,
      );
      assert.equal((error as GGenError).code, "PROCESS_EXITED");
      assert.deepEqual(tried, ["cuda"]);
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  },
);
