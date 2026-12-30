import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { access, mkdir, readFile, rm, stat, symlink, writeFile } from "node:fs/promises";
import { once } from "node:events";
import { type AddressInfo, createServer } from "node:net";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { platform } from "../src/binary.ts";
import { SERVER_VERSION } from "../src/version.ts";
import { GGen, GGenError, type GGenProgress } from "../src/index.ts";
import { binary, binaryDir, port, stop, temp } from "./support.ts";

let bin: string;
let models: string;
let out: string;

before(async () => {
  [bin, models, out] = [await binaryDir(), await temp("models"), await temp("out")];
});

after(async () => {
  for (const dir of [bin, models, out]) await rm(dir, { recursive: true, force: true });
});

const open = () => GGen.open({ binaryDir: bin, modelDir: models, backend: "cpu", engine: "fake" });
const image = { prompt: "A white ceramic teapot.", width: 256, height: 256 };

async function rejection(promise: Promise<unknown>): Promise<unknown> {
  return promise.then(
    () => assert.fail("expected a rejection"),
    (e: unknown) => e,
  );
}

test("outputs can be read, streamed and saved, and unsaved ones go at close", async () => {
  const ggen = await open();
  const first = await ggen.run("krea2/image.generate", {
    inputs: { ...image, seed: 1 },
    id: "kept",
  });
  const second = await ggen.run("krea2/image.generate", {
    inputs: { ...image, seed: 2 },
  });
  const bytes = await first.image.bytes();
  assert.equal(bytes.length, first.image.size);
  const streamed = new Uint8Array(await new Response(first.image.stream()).arrayBuffer());
  assert.deepEqual(streamed, bytes);
  const saved = join(out, "nested", "teapot.png");
  await first.image.save(saved);
  assert.equal(first.image.file, saved);
  assert.deepEqual(await readFile(saved), Buffer.from(bytes));
  const again = await ggen.run("krea2/image.generate", {
    inputs: { ...image, seed: 1 },
    id: "kept",
  });
  assert.equal(again.image.file, saved);
  assert.deepEqual(await again.image.bytes(), bytes);
  const moved = join(out, "moved.png");
  await again.image.save(moved);
  assert.equal(first.image.file, moved);
  assert.deepEqual(await first.image.bytes(), bytes);
  const other = await ggen.run("krea2/image.generate", { inputs: { ...image, seed: 3 } });
  const overwritten = join(out, "overwritten.png");
  await other.image.save(overwritten);
  await first.image.save(overwritten);
  assert.throws(() => other.image.file, /overwritten/);
  const third = await ggen.run("krea2/image.generate", { inputs: { ...image, seed: 4 } });
  const linked = join(out, "linked");
  await symlink(out, linked);
  await third.image.save(join(linked, "overwritten.png"));
  assert.throws(() => first.image.file, /overwritten/);
  const unsaved = second.image.file;
  await ggen.close();
  assert.equal((await stat(join(out, "overwritten.png"))).size, third.image.size);
  await assert.rejects(access(unsaved));
});

test("a job and its unsaved outputs go after outputTtl", async (t) => {
  const ggen = await GGen.open({
    binaryDir: bin,
    modelDir: models,
    backend: "cpu",
    engine: "fake",
    outputTtl: 2,
  });
  t.after(() => ggen.close());
  const run = (id: string) => ggen.run("krea2/image.generate", { inputs: image, id });
  const kept = await run("kept");
  const saved = join(out, "expired.png");
  await kept.image.save(saved);
  const unsaved = (await run("unsaved")).image.file;
  const deadline = Date.now() + 30_000;
  while (existsSync(unsaved)) {
    assert.ok(Date.now() < deadline, `${unsaved} outlived outputTtl`);
    await delay(50);
  }
  assert.equal(kept.image.file, saved);
  assert.equal((await stat(saved)).size, kept.image.size);
  assert.notEqual((await run("kept")).image.file, saved);
});

test("jobs run concurrently and report status and progress", async (t) => {
  const ggen = await open();
  t.after(() => ggen.close());
  const seen: GGenProgress[] = [];
  const [a, b] = await Promise.all([
    ggen.run("krea2/image.generate", {
      inputs: { ...image, steps: 40 },
      onProgress: (p) => seen.push(p),
    }),
    ggen.run("qwen3_tts/audio.speech", {
      inputs: {
        prompt: "Hello.",
        references: [
          { audio: join(import.meta.dirname, "../../../tests/conformance/media/voice.wav") },
        ],
      },
    }),
  ]);
  assert.equal(a.image.width, 256);
  assert.equal(b.audio.channels, 1);
  assert.equal(seen[0]!.status, "queued");
  assert.ok(seen.some((p) => p.status === "running" && typeof p.fraction === "number"));
});

test("an aborted job rejects with the signal's reason", async (t) => {
  const ggen = await open();
  t.after(() => ggen.close());
  const controller = new AbortController();
  const reason = new Error("stop");
  const job = ggen.run("stable_audio/audio.generate", {
    inputs: { prompt: "Rain.", steps: 1000 },
    signal: controller.signal,
    onProgress: (p) => p.fraction !== null && controller.abort(reason),
  });
  assert.equal(await rejection(job), reason);
  const already = ggen.run("krea2/image.generate", {
    inputs: image,
    signal: controller.signal,
  });
  assert.equal(await rejection(already), reason);
  const after = await ggen.run("krea2/image.generate", { inputs: image });
  assert.ok(after.image);
});

test("close cancels running jobs", async () => {
  const ggen = await open();
  const job = ggen.run("stable_audio/audio.generate", {
    inputs: { prompt: "Rain.", steps: 1000 },
  });
  const failed = rejection(job);
  await new Promise((resolve) => setTimeout(resolve, 100));
  await ggen.close();
  const error = await failed;
  assert.ok(error instanceof GGenError);
  assert.equal(error.code, "CANCELLED");
});

test("a process that died rejects jobs with PROCESS_EXITED and its stderr", async (t) => {
  const ggen = await open();
  t.after(() => ggen.close());
  const job = ggen.run("stable_audio/audio.generate", {
    inputs: { prompt: "Rain.", steps: 1000 },
  });
  const failed = rejection(job);
  await new Promise((resolve) => setTimeout(resolve, 100));
  process.kill(ggen.pid!, "SIGKILL");
  for (const error of [
    await failed,
    await rejection(ggen.run("krea2/image.generate", { inputs: image })),
  ]) {
    assert.ok(error instanceof GGenError);
    assert.equal(error.code, "PROCESS_EXITED");
    assert.equal(typeof error.stderr, "string");
  }
});

test("a job ID resubmitted while running is a conflict", async (t) => {
  const ggen = await open();
  t.after(() => ggen.close());
  const first = ggen.run("krea2/image.generate", {
    inputs: { ...image, steps: 10 },
    id: "same",
  });
  const controller = new AbortController();
  const second = ggen.run("krea2/image.generate", {
    inputs: image,
    id: "same",
    signal: controller.signal,
  });
  controller.abort();
  const error = await rejection(second);
  assert.equal((error as GGenError).code, "JOB_CONFLICT");
  assert.ok((await first).image);
});

test("a job ID that is not a well-formed string is refused before sending", async (t) => {
  const ggen = await open();
  t.after(() => ggen.close());
  for (const id of [1 as unknown as string, "\ud800"]) {
    const error = await rejection(ggen.run("krea2/image.generate", { inputs: image, id }));
    assert.equal((error as GGenError).code, "INPUT_INVALID");
    assert.equal((error as GGenError).field, "id");
  }
  assert.ok((await ggen.run("krea2/image.generate", { inputs: image })).image);
});

test("a progress handler that throws fails only its own job", async (t) => {
  const ggen = await open();
  t.after(() => ggen.close());
  const thrown = new Error("handler");
  const job = ggen.run("stable_audio/audio.generate", {
    inputs: { prompt: "Rain.", steps: 1000 },
    onProgress: (p) => {
      if (p.fraction !== null) throw thrown;
    },
  });
  assert.equal(await rejection(job), thrown);
  const rejected = new Error("async handler");
  const asynchronous = ggen.run("stable_audio/audio.generate", {
    inputs: { prompt: "Rain.", steps: 1000 },
    onProgress: async (p) => {
      if (p.fraction !== null) throw rejected;
    },
  });
  assert.equal(await rejection(asynchronous), rejected);
  const late = new Error("late handler");
  const slow = ggen.run("krea2/image.generate", {
    inputs: image,
    onProgress: async (p) => {
      if (p.status !== "running") return;
      await new Promise((resolve) => setTimeout(resolve, 300));
      throw late;
    },
  });
  assert.equal(await rejection(slow), late);
  assert.ok((await ggen.run("krea2/image.generate", { inputs: image })).image);
});

test("a request over the session's line limit is refused before sending", async (t) => {
  const ggen = await open();
  t.after(() => ggen.close());
  const error = await rejection(
    ggen.run("krea2/image.generate", { inputs: { ...image, prompt: "a".repeat(17 << 20) } }),
  );
  assert.equal((error as GGenError).code, "PAYLOAD_TOO_LARGE");
  assert.ok((await ggen.run("krea2/image.generate", { inputs: image })).image);
});

test("a video format chosen at run time gives either shape", async (t) => {
  const ggen = await open();
  t.after(() => ggen.close());
  const choices = [{ video: "webm" }, { images: "png" }] as const;
  const formats: { video: "webm" } | { images: "png" } =
    choices[Number(process.env.GGEN_TEST_FRAMES ?? 1)]!;
  const result = await ggen.run("ltx2/video.generate", {
    inputs: { prompt: "Steam.", width: 64, height: 64, length: 9 },
    formats,
  });
  // @ts-expect-error either shape may lack `video`
  void result.video;
  assert.ok("frames" in result && result.frames.items.length === 9);
  const frame = await ggen.run("ltx2/video.generate", {
    inputs: { prompt: "Steam.", width: 64, height: 64, length: 9 },
    formats: { image: "png", frame: 3 },
  });
  // @ts-expect-error one frame has no `frames`
  void frame.frames;
  assert.equal(frame.image.mediaType, "image/png");
  const one = { image: "png", frame: 3 } as const;
  // @ts-expect-error one frame is not all frames
  const all: { images: "png" } = one;
  void all;
  const unnamed = () =>
    ggen.run("ltx2/video.generate", {
      inputs: { prompt: "Steam.", width: 64, height: 64 },
      // @ts-expect-error one frame of a video names its frame
      formats: { image: "png" },
    });
  void unnamed;
  const beside = await ggen.run("ltx2/video.generate", {
    inputs: { prompt: "Steam.", width: 64, height: 64, length: 9 },
    formats: { video: "webm", frames: [0, -1] },
  });
  assert.equal(beside.video.count, 9);
  assert.equal(beside.frames.items.length, 2);
  assert.equal(beside.frames.fps, undefined);
  assert.deepEqual(beside.request.formats, { video: "webm", frames: [0, 8] });
  const last = await ggen.run("ltx2/video.generate", {
    inputs: {
      prompt: "Steam.",
      width: 64,
      height: 64,
      images: [beside.frames.items[1]!.file],
      length: 9,
    },
  });
  assert.equal(last.video.count, 9);
  const maybe = (formats: { video: "webm"; frames?: number[] }) =>
    ggen.run("ltx2/video.generate", {
      inputs: { prompt: "Steam.", width: 64, height: 64 },
      formats,
    });
  // @ts-expect-error optional `frames` may be absent
  const either = async () => (await maybe({ video: "webm" })).frames;
  void either;
  const audio = await ggen.run("ltx2/video.generate", {
    inputs: { prompt: "Steam.", width: 64, height: 64, length: 9 },
    formats: { audio: "wav" },
  });
  // @ts-expect-error the audio alone has no `video`
  void audio.video;
  assert.equal(audio.audio.mediaType, "audio/wav");
  const values = () =>
    ggen.run("video_depth_anything/video.geometry", {
      inputs: { videos: [{ path: "clip.webm" }] },
      formats: { raster: "f32" },
    });
  const count = async () => (await values()).depth.count;
  // @ts-expect-error the values alone have no `video`
  const missing = async () => (await values()).video;
  const tracks = () =>
    ggen.run("sam3_1/video.segment", {
      inputs: { videos: [{ path: "clip.webm" }], prompt: "cup" },
      formats: { images: "png" },
    });
  const named = async () => [(await tracks()).frames, (await tracks()).tracks];
  void [count, missing, named];
  const omitted = await ggen.run("ltx2/video.generate", {
    inputs: { prompt: "Steam.", width: 64, height: 64, length: 9 },
  });
  // @ts-expect-error omitted `formats` are webm
  void omitted.frames;
  assert.ok("video" in omitted);
});

test("bundle takes binaryDir and backends together", async () => {
  for (const [options, field] of [
    [{ binaryDir: out }, "backends"],
    [{ backends: ["cpu"] }, "binaryDir"],
  ] as const) {
    const error = await rejection(GGen.bundle(options));
    assert.equal((error as GGenError).code, "INPUT_INVALID");
    assert.equal((error as GGenError).field, field);
  }
});

test("download false fetches no weights", async (t) => {
  const ggen = await GGen.open({
    binaryDir: bin,
    modelDir: models,
    backend: "cpu",
    engine: "fake",
    download: false,
  });
  t.after(() => ggen.close());
  const error = await rejection(ggen.run("krea2/image.generate", { inputs: image }));
  assert.equal((error as GGenError).code, "MODEL_UNAVAILABLE");
});

test("device selects the index of a device of the backend", async () => {
  const options = { binaryDir: bin, modelDir: models, backend: "cpu", engine: "fake" } as const;
  await (await GGen.open({ ...options, device: 0 })).close();
  const error = await rejection(GGen.open({ ...options, device: 1 }));
  assert.match((error as GGenError).message, /unavailable device index/);
});

test("options of a local session are refused with url, and apiKey without it", async () => {
  const url = "http://127.0.0.1:1";
  const relay = await rejection(
    // @ts-expect-error device applies only without url
    GGen.open({ binaryDir: bin, url, device: 1, backend: "cpu", modelDir: models }),
  );
  assert.equal((relay as GGenError).code, "INPUT_INVALID");
  assert.equal((relay as GGenError).field, "modelDir");
  assert.match((relay as GGenError).message, /^modelDir, backend, device: only without url$/);
  // @ts-expect-error apiKey applies only with url
  const local = await rejection(GGen.open({ binaryDir: bin, apiKey: "secret" }));
  assert.equal((local as GGenError).code, "INPUT_INVALID");
  assert.equal((local as GGenError).field, "apiKey");
});

test("health reports the device and the loaded model, and rejects once closed", async () => {
  const ggen = await open();
  const idle = await ggen.health();
  assert.equal(idle.backend, "cpu");
  assert.equal(idle.device, 0);
  assert.ok(idle.devices.some((device) => device.index === idle.device));
  assert.equal(idle.loaded, null);
  await ggen.run("krea2/image.generate", { inputs: image });
  assert.equal((await ggen.health()).loaded?.family, "krea2");
  await ggen.close();
  const error = await rejection(ggen.health());
  assert.ok(error instanceof GGenError);
});

test("a missing binary with download false is BINARY_UNAVAILABLE", async () => {
  const empty = await temp("empty");
  try {
    for (const backend of ["cpu", "auto"] as const) {
      const error = await rejection(GGen.open({ binaryDir: empty, backend, download: false }));
      assert.equal((error as GGenError).code, "BINARY_UNAVAILABLE");
    }
  } finally {
    await rm(empty, { recursive: true, force: true });
  }
});

test("a request that is not JSON is INPUT_INVALID", async () => {
  const ggen = await open();
  for (const seed of [NaN, Infinity, 1n as unknown as number]) {
    const error = await rejection(ggen.run("krea2/image.generate", { inputs: { ...image, seed } }));
    assert.ok(error instanceof GGenError);
    assert.equal(error.code, "INPUT_INVALID");
  }
  await ggen.close();
});

test("an unknown backend is INPUT_INVALID", async () => {
  const empty = await temp("empty");
  try {
    const backend = "opengl" as "cpu";
    const error = await rejection(GGen.open({ binaryDir: empty, backend, download: false }));
    assert.equal((error as GGenError).code, "INPUT_INVALID");
    assert.equal((error as GGenError).field, "backend");
  } finally {
    await rm(empty, { recursive: true, force: true });
  }
});

test("a session that fails to start reports its error", async () => {
  const closed = createServer().listen(0, "127.0.0.1");
  await once(closed, "listening");
  const { port } = closed.address() as AddressInfo;
  closed.close();
  const error = await rejection(GGen.open({ binaryDir: bin, url: `http://127.0.0.1:${port}` }));
  assert.ok(error instanceof GGenError, String(error));
});

test("url relays jobs to a server with the API key", async () => {
  const server = spawn(
    binary,
    ["serve", "--engine", "fake", "--exit-on-stdin-eof", "--model-dir", models],
    { env: { ...process.env, GGEN_API_KEY: "secret" }, stdio: ["pipe", "pipe", "inherit"] },
  );
  try {
    const url = `http://127.0.0.1:${await port(server)}`;
    const ggen = await GGen.open({ binaryDir: bin, url, apiKey: "secret", download: false });
    try {
      const { image: output } = await ggen.run("krea2/image.generate", { inputs: image });
      assert.equal(output.height, 256);
      assert.equal((await ggen.health()).loaded?.family, "krea2");
    } finally {
      await ggen.close();
    }
    const denied = await rejection(GGen.open({ binaryDir: bin, url, apiKey: "wrong" }));
    assert.ok(denied instanceof GGenError);
  } finally {
    await stop(server);
  }
});

test("the caller's GGEN_API_KEY is not passed on", async () => {
  const options = { binaryDir: bin, modelDir: models, backend: "cpu", engine: "fake" } as const;
  process.env.GGEN_API_KEY = "secret";
  try {
    const open = await GGen.serve(options);
    try {
      await (await GGen.open({ binaryDir: bin, url: open.url })).close();
    } finally {
      await open.close();
    }
    const keyed = await GGen.serve({ ...options, apiKey: "secret" });
    try {
      await assert.rejects(
        GGen.open({ binaryDir: bin, url: keyed.url }),
        (error) => error instanceof GGenError && error.code === "UNAUTHORIZED",
      );
    } finally {
      await keyed.close();
    }
  } finally {
    delete process.env.GGEN_API_KEY;
  }
});

test("an empty API key starts no server", async () => {
  await assert.rejects(
    GGen.serve({ binaryDir: bin, modelDir: models, backend: "cpu", engine: "fake", apiKey: "" }),
    { code: "INPUT_INVALID", field: "apiKey" },
  );
});

test("serve starts a server that url relays to, and close ends it", async () => {
  const server = await GGen.serve({
    binaryDir: bin,
    modelDir: models,
    backend: "cpu",
    engine: "fake",
    host: "0.0.0.0",
    apiKey: "secret",
  });
  try {
    assert.equal(server.backend, "cpu");
    assert.equal(server.host, "0.0.0.0");
    assert.equal(server.url, `http://127.0.0.1:${server.port}`);
    const ggen = await GGen.open({ binaryDir: bin, url: server.url, apiKey: "secret" });
    try {
      const { image: output } = await ggen.run("krea2/image.generate", { inputs: image });
      assert.equal(output.height, 256);
    } finally {
      await ggen.close();
    }
  } finally {
    await server.close();
  }
  await server.exited;
  assert.ok(server.pid !== undefined && !alive(server.pid));
});

test("a server that fails to start reports its error", async () => {
  const error = await rejection(
    GGen.serve({ binaryDir: bin, backend: "cpu", engine: "fake", host: "localhost" }),
  );
  assert.equal((error as GGenError).code, "PROCESS_EXITED");
  assert.match((error as GGenError).stderr ?? "", /localhost/);
});

test(
  "a server whose first line is not the listening event is PROCESS_EXITED",
  {
    skip: process.platform === "win32",
  },
  async () => {
    const dir = await temp("null");
    try {
      const bin = join(dir, SERVER_VERSION, `${platform()}-cpu`, "bin");
      await mkdir(bin, { recursive: true });
      await writeFile(
        join(bin, "ggen"),
        `#!/bin/sh\n[ "$1" = --version ] && echo "ggen ${SERVER_VERSION}" && exit\necho null\nexec sleep 60\n`,
        { mode: 0o755 },
      );
      const error = await rejection(GGen.serve({ binaryDir: dir, backend: "cpu" }));
      assert.equal((error as GGenError).code, "PROCESS_EXITED");
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  },
);

test("a server that exits on its own rejects exited", async () => {
  const server = await GGen.serve({
    binaryDir: bin,
    modelDir: models,
    backend: "cpu",
    engine: "fake",
  });
  process.kill(server.pid!, "SIGKILL");
  const error = await rejection(server.exited);
  assert.equal((error as GGenError).code, "PROCESS_EXITED");
  await server.close();
});

function alive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}

test("an idle session does not keep the caller's process alive", async () => {
  const entry = new URL("../src/index.ts", import.meta.url).href;
  const program = `
    import { GGen } from ${JSON.stringify(entry)};
    const ggen = await GGen.open(${JSON.stringify({ binaryDir: bin, modelDir: models, backend: "cpu", engine: "fake" })});
    const { image } = await ggen.run("krea2/image.generate", { inputs: ${JSON.stringify(image)} });
    console.log(image.width);
  `;
  const child = spawn(process.execPath, ["--input-type=module", "-e", program], {
    stdio: ["ignore", "pipe", "inherit"],
  });
  let stdout = "";
  child.stdout.setEncoding("utf8").on("data", (chunk: string) => (stdout += chunk));
  const timer = setTimeout(() => child.kill(), 10_000);
  const [code] = (await once(child, "exit")) as [number | null];
  clearTimeout(timer);
  assert.equal(code, 0);
  assert.equal(stdout.trim(), "256");
});

test("a kind named like an Object property is an ordinary unknown kind", async (t) => {
  const ggen = await open();
  t.after(() => ggen.close());
  const error = await rejection(
    ggen.run("constructor" as "krea2/image.generate", { inputs: image }),
  );
  assert.ok(error instanceof GGenError);
  assert.notEqual(error.code, undefined);
});
