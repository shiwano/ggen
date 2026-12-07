import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { mkdir, readFile, readdir, rm, stat, writeFile } from "node:fs/promises";
import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { deflateRawSync } from "node:zlib";
import { GGenError } from "../src/index.ts";
import {
  defaultBinaryDir,
  listDevices,
  type Manifest,
  platform,
  resolveBinary,
  serverVersion,
  withBinary,
} from "../src/binary.ts";
import { root, temp } from "./support.ts";

const unix = process.platform !== "win32";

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

function script(devices: string[], version = serverVersion()): string {
  const list = devices.map((backend) => ({ backend, index: 0, name: backend, memoryTotal: 1 }));
  return `#!/bin/sh\n[ "$1" = --version ] && { echo "ggen ${version}"; exit; }\necho '${JSON.stringify({ devices: list })}'\n`;
}

const archives: Record<string, Buffer> = {};
let server: Server;
let base: string;
let requests: string[] = [];

before(async () => {
  server = createServer((req, res) => {
    requests.push(req.url!);
    const body = archives[req.url!.slice(1)];
    res.writeHead(body ? 200 : 404).end(body);
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  base = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
});

after(() => server.close());

function manifest(backends: Record<string, Buffer>, digest?: string): Manifest {
  const entries: Manifest["archives"] = {};
  for (const [backend, body] of Object.entries(backends)) {
    const key = `${platform()}-${backend}`;
    archives[key] = body;
    entries[key] = {
      url: `${base}/${key}`,
      sha256: digest ?? createHash("sha256").update(body).digest("hex"),
      size: body.length,
    };
  }
  return { version: serverVersion(), archives: entries };
}

test("a binary is downloaded, verified and extracted once", { skip: !unix }, async () => {
  const dir = await temp("download");
  try {
    const source = manifest({
      cpu: zip([
        ["bin/ggen", script(["cpu"]), 0o755],
        ["lib/libengine.so", "engine", 0o644],
      ]),
    });
    requests = [];
    const progress: number[] = [];
    const options = {
      binaryDir: dir,
      backend: "cpu" as const,
      manifest: source,
      onDownload: (p: { completed: number }) => progress.push(p.completed),
    };
    const { path, backend } = await resolveBinary(options);
    assert.equal(backend, "cpu");
    assert.equal(path, join(dir, `${platform()}-cpu`, "bin", "ggen"));
    assert.equal((await stat(path)).mode & 0o777, 0o755);
    assert.equal(
      await readFile(join(dir, `${platform()}-cpu`, "lib", "libengine.so"), "utf8"),
      "engine",
    );
    assert.equal(progress.at(-1), source.archives[`${platform()}-cpu`]!.size);
    assert.equal(requests.length, 1);
    await resolveBinary(options);
    assert.equal(requests.length, 1);
    assert.deepEqual(await readdir(dir), [`${platform()}-cpu`]);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});

test("an archive without the executable is not placed", async () => {
  const dir = await temp("noexe");
  try {
    const source = manifest({ cpu: zip([["lib/libengine.so", "x", 0o644]]) });
    const error = await resolveBinary({ binaryDir: dir, backend: "cpu", manifest: source }).then(
      () => assert.fail("expected a rejection"),
      (e: unknown) => e,
    );
    assert.equal((error as GGenError).code, "BINARY_UNAVAILABLE");
    assert.match((error as GGenError).message, /no ggen executable/);
    assert.deepEqual(await readdir(dir), []);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});

test("an archive that fails verification is not placed", async () => {
  const dir = await temp("mismatch");
  try {
    const source = manifest({ cpu: zip([["bin/ggen", "x", 0o755]]) }, "0".repeat(64));
    const error = await resolveBinary({ binaryDir: dir, backend: "cpu", manifest: source }).then(
      () => assert.fail("expected a rejection"),
      (e: unknown) => e,
    );
    assert.ok(error instanceof GGenError);
    assert.equal(error.code, "BINARY_UNAVAILABLE");
    assert.match(error.message, /SHA-256/);
    assert.deepEqual(await readdir(dir), []);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});

test(
  "devices are listed by an installed binary that runs, else by the downloaded CPU one",
  { skip: !unix || platform() === "darwin-arm64" },
  async () => {
    const dir = await temp("devices");
    try {
      const source = manifest({
        cpu: zip([["bin/ggen", script(["vulkan", "cpu"]), 0o755]]),
        cuda: zip([["bin/ggen", "#!/bin/sh\nexit 127\n", 0o755]]),
        vulkan: zip([["bin/ggen", script(["vulkan", "cpu"]), 0o755]]),
      });
      await resolveBinary({ binaryDir: dir, backend: "cuda", manifest: source });
      await resolveBinary({ binaryDir: dir, backend: "vulkan", manifest: source });
      requests = [];
      const vulkan = await listDevices({ binaryDir: dir, manifest: source });
      assert.deepEqual(vulkan, [
        { backend: "vulkan", index: 0, name: "vulkan", memoryTotal: 1 },
        { backend: "cpu", index: 0, name: "cpu", memoryTotal: 1 },
      ]);
      assert.deepEqual(requests, []);
      await rm(join(dir, `${platform()}-vulkan`), { recursive: true });
      const offline = await listDevices({ binaryDir: dir, manifest: source, download: false }).then(
        () => assert.fail("expected a rejection"),
        (e: unknown) => e,
      );
      assert.equal((offline as GGenError).code, "PROCESS_EXITED");
      const cpu = await listDevices({ binaryDir: dir, manifest: source });
      assert.deepEqual(
        cpu.map((device) => device.backend),
        ["vulkan", "cpu"],
      );
      assert.deepEqual(requests, [`/${platform()}-cpu`]);
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  },
);

function withProbe(source: Manifest, body: string): Manifest {
  const name = `ggen-probe-${platform()}`;
  archives[name] = Buffer.from(body);
  const entry = {
    url: `${base}/${name}`,
    sha256: createHash("sha256").update(body).digest("hex"),
    size: Buffer.byteLength(body),
  };
  return { ...source, probes: { [platform()]: entry } };
}

function probe(devices: string[]): string {
  return script(devices).replace("#!/bin/sh\n", "#!/bin/sh\n[ $# -eq 0 ] || exit 2\n");
}

test(
  "ggen-probe lists the devices and picks the backend without the CPU archive",
  { skip: !unix || platform() === "darwin-arm64" },
  async () => {
    const dir = await temp("ggen-probe");
    try {
      const source = withProbe(
        manifest({
          cpu: zip([["bin/ggen", script(["cpu"]), 0o755]]),
          vulkan: zip([["bin/ggen", script(["vulkan", "cpu"]), 0o755]]),
        }),
        probe(["vulkan", "cpu"]),
      );
      requests = [];
      const listed = await listDevices({ binaryDir: dir, manifest: source });
      assert.deepEqual(
        listed.map((device) => device.backend),
        ["vulkan", "cpu"],
      );
      await listDevices({ binaryDir: dir, manifest: source, download: false });
      assert.deepEqual(requests, [`/ggen-probe-${platform()}`]);
      const auto = await resolveBinary({ binaryDir: dir, backend: "auto", manifest: source });
      assert.equal(auto.backend, "vulkan");
      assert.deepEqual(requests, [`/ggen-probe-${platform()}`, `/${platform()}-vulkan`]);
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  },
);

test(
  "ggen-probe lists the devices when the installed binaries fail to run",
  { skip: !unix || platform() === "darwin-arm64" },
  async () => {
    const dir = await temp("ggen-probe-broken");
    try {
      const source = withProbe(
        manifest({ cpu: zip([["bin/ggen", "#!/bin/sh\nexit 127\n", 0o755]]) }),
        probe(["cpu"]),
      );
      await resolveBinary({ binaryDir: dir, backend: "cpu", manifest: source });
      const listed = await listDevices({ binaryDir: dir, manifest: source });
      assert.deepEqual(
        listed.map((device) => device.backend),
        ["cpu"],
      );
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  },
);

test(
  "auto probes with the CPU archive when ggen-probe fails",
  { skip: !unix || platform() === "darwin-arm64" },
  async () => {
    const dir = await temp("ggen-probe-fails");
    try {
      const source = withProbe(
        manifest({
          cpu: zip([["bin/ggen", script(["vulkan", "cpu"]), 0o755]]),
          vulkan: zip([["bin/ggen", script(["vulkan", "cpu"]), 0o755]]),
        }),
        "#!/bin/sh\nexit 1\n",
      );
      const auto = await resolveBinary({ binaryDir: dir, backend: "auto", manifest: source });
      assert.equal(auto.backend, "vulkan");
      const listed = await listDevices({ binaryDir: dir, manifest: source });
      assert.equal(listed[0]?.backend, "vulkan");
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  },
);

test(
  "auto picks the first backend the devices report",
  { skip: !unix || platform() === "darwin-arm64" },
  async () => {
    const dir = await temp("auto");
    try {
      const source = manifest({
        cpu: zip([["bin/ggen", script(["vulkan", "cpu"]), 0o755]]),
        cuda: zip([["bin/ggen", script([]), 0o755]]),
        vulkan: zip([["bin/ggen", script([]), 0o755]]),
      });
      requests = [];
      const auto = await resolveBinary({ binaryDir: dir, backend: "auto", manifest: source });
      assert.equal(auto.backend, "vulkan");
      assert.deepEqual(requests.sort(), [`/${platform()}-cpu`, `/${platform()}-vulkan`]);
      const offline = await resolveBinary({
        binaryDir: dir,
        backend: "auto",
        manifest: source,
        download: false,
      });
      assert.equal(offline.backend, "vulkan");
      await rm(join(dir, `${platform()}-vulkan`), { recursive: true });
      const cpu = await resolveBinary({
        binaryDir: dir,
        backend: "auto",
        manifest: source,
        download: false,
      });
      assert.equal(cpu.backend, "cpu");
      const installed = await resolveBinary({
        binaryDir: dir,
        backend: "auto",
        manifest: { version: source.version, archives: {} },
      });
      assert.equal(installed.backend, "cpu");
      assert.equal(requests.length, 2);
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  },
);

test(
  "auto prefers rocm to vulkan when the devices report both",
  { skip: !unix || platform() === "darwin-arm64" },
  async () => {
    const dir = await temp("rocm");
    try {
      const source = manifest({
        cpu: zip([["bin/ggen", script(["rocm", "vulkan", "cpu"]), 0o755]]),
        rocm: zip([["bin/ggen", script([]), 0o755]]),
        vulkan: zip([["bin/ggen", script([]), 0o755]]),
      });
      const auto = await resolveBinary({ binaryDir: dir, backend: "auto", manifest: source });
      assert.equal(auto.backend, "rocm");
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  },
);

test("the default binaryDir is under the cache directory", () => {
  const saved = { ...process.env };
  try {
    delete process.env.GGEN_CACHE_DIR;
    process.env.XDG_CACHE_HOME = join("/x", "cache");
    assert.equal(defaultBinaryDir("1.2.3"), join("/x", "cache", "ggen", "bin", "1.2.3"));
    process.env.GGEN_CACHE_DIR = join("/y");
    assert.equal(defaultBinaryDir("1.2.3"), join("/y", "bin", "1.2.3"));
  } finally {
    process.env = saved;
  }
});

test(
  "the manifest saved in binaryDir is used and checked without fetching it",
  { skip: !unix },
  async () => {
    const dir = await temp("saved");
    try {
      const body = zip([["bin/ggen", script(["cpu"]), 0o755]]);
      const saved = { ...manifest({ cpu: body }), version: serverVersion() };
      await mkdir(dir, { recursive: true });
      await writeFile(join(dir, "manifest.json"), JSON.stringify(saved));
      requests = [];
      const { backend } = await resolveBinary({ binaryDir: dir, backend: "cpu" });
      assert.equal(backend, "cpu");
      assert.deepEqual(requests, [`/${platform()}-cpu`]);
      const other = {
        ...saved,
        archives: {
          [`${platform()}-cpu`]: {
            ...saved.archives[`${platform()}-cpu`]!,
            sha256: "0".repeat(64),
          },
        },
      };
      await writeFile(join(dir, "manifest.json"), JSON.stringify(other));
      const error = await resolveBinary({ binaryDir: dir, backend: "cpu" }).then(
        () => undefined,
        (e: unknown) => e,
      );
      assert.ok(error instanceof GGenError);
      assert.match(error.message, /another archive than the manifest of/);
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  },
);

test(
  "an installed binary runs without the release manifest, and a binaryDir of another version is refused",
  { skip: !unix || platform() === "darwin-arm64" },
  async () => {
    const dir = await temp("local");
    try {
      const source = {
        ...manifest({ cpu: zip([["bin/ggen", script(["cpu"]), 0o755]]) }),
        version: serverVersion(),
      };
      await resolveBinary({ binaryDir: dir, backend: "cpu", manifest: source });
      const auto = await resolveBinary({ binaryDir: dir });
      assert.equal(auto.backend, "cpu");
      assert.deepEqual(await readdir(dir), [`${platform()}-cpu`]);
      await writeFile(join(dir, "manifest.json"), JSON.stringify({ version: serverVersion() }));
      assert.equal((await resolveBinary({ binaryDir: dir, download: false })).backend, "cpu");
      await writeFile(join(dir, "manifest.json"), JSON.stringify({ ...source, version: "0.0.1" }));
      const error = await resolveBinary({ binaryDir: dir, download: false }).then(
        () => undefined,
        (e: unknown) => e,
      );
      assert.ok(error instanceof GGenError);
      assert.match(error.message, /holds the binaries of ggen 0\.0\.1/);
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  },
);

test(
  "auto falls back to the release manifest when the installed binaries cannot run",
  { skip: !unix || platform() === "darwin-arm64" },
  async () => {
    const dir = await temp("fallback");
    const real = globalThis.fetch;
    try {
      const release = {
        ...manifest({
          cuda: zip([["bin/ggen", script(["cpu"]), 0o755]]),
          cpu: zip([["bin/ggen", script(["cpu"]), 0o755]]),
        }),
        version: serverVersion(),
      };
      const cuda = `${platform()}-cuda`;
      await resolveBinary({
        binaryDir: dir,
        backend: "cuda",
        manifest: { ...release, archives: { [cuda]: release.archives[cuda]! } },
      });
      const fetched: string[] = [];
      globalThis.fetch = async (input, init) => {
        const url = String(input);
        if (!url.startsWith("https://github.com/")) return real(input, init);
        fetched.push(url);
        return new Response(JSON.stringify(release));
      };
      const auto = await resolveBinary({ binaryDir: dir });
      assert.equal(auto.backend, "cpu");
      assert.deepEqual(fetched, [
        `https://github.com/shiwano/ggen/releases/download/v${serverVersion()}/manifest.json`,
      ]);
      assert.ok((await readdir(dir)).includes("manifest.json"));
    } finally {
      globalThis.fetch = real;
      await rm(dir, { recursive: true, force: true });
    }
  },
);

test(
  "a backend the saved manifest lacks comes from the release, and an old binary without a manifest is refused",
  { skip: !unix },
  async () => {
    const dir = await temp("partial");
    const real = globalThis.fetch;
    try {
      const release = {
        ...manifest({
          cpu: zip([["bin/ggen", script(["cpu"]), 0o755]]),
          vulkan: zip([["bin/ggen", script(["cpu"]), 0o755]]),
        }),
        version: serverVersion(),
      };
      const vulkan = `${platform()}-vulkan`;
      const saved = JSON.stringify({
        ...release,
        archives: { [vulkan]: release.archives[vulkan] },
      });
      await mkdir(dir, { recursive: true });
      await writeFile(join(dir, "manifest.json"), saved);
      globalThis.fetch = async (input, init) =>
        String(input).startsWith("https://github.com/")
          ? new Response(JSON.stringify(release))
          : real(input, init);
      assert.equal((await resolveBinary({ binaryDir: dir, backend: "cpu" })).backend, "cpu");
      assert.equal(await readFile(join(dir, "manifest.json"), "utf8"), saved);

      const old = await temp("old");
      try {
        const source = manifest({ cpu: zip([["bin/ggen", script(["cpu"], "0.0.1"), 0o755]]) });
        await resolveBinary({ binaryDir: old, backend: "cpu", manifest: source });
        const error = await resolveBinary({ binaryDir: old, backend: "cpu", download: false }).then(
          () => undefined,
          (e: unknown) => e,
        );
        assert.ok(error instanceof GGenError);
        assert.match(error.message, /is ggen 0\.0\.1, not /);
      } finally {
        await rm(old, { recursive: true, force: true });
      }
    } finally {
      globalThis.fetch = real;
      await rm(dir, { recursive: true, force: true });
    }
  },
);

test(
  "auto fetches the release manifest when an installed binary reports a GPU it lacks",
  { skip: !unix || platform() === "darwin-arm64" },
  async () => {
    const dir = await temp("upgrade");
    const real = globalThis.fetch;
    try {
      const release = manifest({
        cpu: zip([["bin/ggen", script(["cuda", "cpu"]), 0o755]]),
        cuda: zip([["bin/ggen", script(["cuda", "cpu"]), 0o755]]),
      });
      const cpu = `${platform()}-cpu`;
      await resolveBinary({
        binaryDir: dir,
        backend: "cpu",
        manifest: { ...release, archives: { [cpu]: release.archives[cpu]! } },
      });
      globalThis.fetch = async (input, init) =>
        String(input).startsWith("https://github.com/")
          ? new Response(JSON.stringify(release))
          : real(input, init);
      assert.equal((await resolveBinary({ binaryDir: dir })).backend, "cuda");
    } finally {
      globalThis.fetch = real;
      await rm(dir, { recursive: true, force: true });
    }
  },
);

test(
  "auto fails when an installed binary reports a GPU it lacks and the release manifest is unreachable",
  { skip: !unix || platform() === "darwin-arm64" },
  async () => {
    const dir = await temp("offline");
    const real = globalThis.fetch;
    try {
      const release = manifest({
        cpu: zip([["bin/ggen", script(["cuda", "cpu"]), 0o755]]),
        cuda: zip([["bin/ggen", script(["cuda", "cpu"]), 0o755]]),
      });
      const cpu = `${platform()}-cpu`;
      await resolveBinary({
        binaryDir: dir,
        backend: "cpu",
        manifest: { ...release, archives: { [cpu]: release.archives[cpu]! } },
      });
      globalThis.fetch = async (input, init) =>
        String(input).startsWith("https://github.com/")
          ? new Response("", { status: 503 })
          : real(input, init);
      await assert.rejects(resolveBinary({ binaryDir: dir }), /HTTP 503/);
      assert.equal((await resolveBinary({ binaryDir: dir, download: false })).backend, "cpu");
    } finally {
      globalThis.fetch = real;
      await rm(dir, { recursive: true, force: true });
    }
  },
);

test(
  "auto reports the download failure when it detects again with the release manifest",
  { skip: !unix || platform() === "darwin-arm64" },
  async () => {
    const dir = await temp("redetect");
    const real = globalThis.fetch;
    try {
      const failing = "#!/bin/sh\nexit 1\n";
      const release = manifest({
        cpu: zip([["bin/ggen", script(["cpu"]), 0o755]]),
        cuda: zip([["bin/ggen", failing, 0o755]]),
      });
      const cuda = `${platform()}-cuda`;
      await resolveBinary({
        binaryDir: dir,
        backend: "cuda",
        manifest: { ...release, archives: { [cuda]: release.archives[cuda]! } },
      });
      const cpu = `${platform()}-cpu`;
      const unreachable = {
        ...release,
        archives: {
          ...release.archives,
          [cpu]: { ...release.archives[cpu]!, url: "https://github.com/unreachable" },
        },
      };
      globalThis.fetch = async (input, init) => {
        const url = String(input);
        if (url.endsWith("/manifest.json")) return new Response(JSON.stringify(unreachable));
        if (url.startsWith("https://github.com/")) return new Response("", { status: 503 });
        return real(input, init);
      };
      await assert.rejects(resolveBinary({ binaryDir: dir }), /cpu: .*503/);
    } finally {
      globalThis.fetch = real;
      await rm(dir, { recursive: true, force: true });
    }
  },
);

test("the package runs the server of this tree and shares its major and minor", async () => {
  const cargo = await readFile(join(root, "Cargo.toml"), "utf8");
  assert.equal(serverVersion(), /^\[package\][^[]*?^version = "([^"]+)"/m.exec(cargo)?.[1]);
  const pkg = JSON.parse(await readFile(new URL("../package.json", import.meta.url), "utf8")) as {
    version: string;
  };
  const [major, minor, patch] = pkg.version.split(".").map(Number);
  const [serverMajor, serverMinor, serverPatch] = serverVersion().split(".").map(Number);
  assert.deepEqual([major, minor], [serverMajor, serverMinor]);
  assert.ok(patch! >= serverPatch!);
});

test(
  "auto probes the next backend when one cannot run, and a cache from another archive is refused",
  { skip: !unix || platform() === "darwin-arm64" },
  async () => {
    const dir = await temp("probe");
    try {
      const source = manifest({
        cuda: zip([["bin/ggen", "#!/bin/sh\nexit 1\n", 0o755]]),
        vulkan: zip([["bin/ggen", script(["vulkan", "cpu"]), 0o755]]),
      });
      const auto = await resolveBinary({ binaryDir: dir, backend: "auto", manifest: source });
      assert.equal(auto.backend, "vulkan");
      const other = manifest({ vulkan: zip([["bin/ggen", script([]), 0o755]]) });
      const error = await resolveBinary({
        binaryDir: dir,
        backend: "vulkan",
        manifest: other,
      }).then(
        () => assert.fail("expected a rejection"),
        (e: unknown) => e,
      );
      assert.match((error as GGenError).message, /another archive/);
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  },
);

test(
  "auto does not fall through to another backend when the chosen one fails to start",
  { skip: !unix || platform() === "darwin-arm64" },
  async () => {
    const dir = await temp("start");
    try {
      const source = manifest({
        cpu: zip([["bin/ggen", script(["cuda", "cpu"]), 0o755]]),
        cuda: zip([["bin/ggen", script([]), 0o755]]),
      });
      const tried: string[] = [];
      const error = await withBinary(
        { binaryDir: dir, backend: "auto", manifest: source },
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

test(
  "auto fails when no binary can report devices",
  { skip: !unix || platform() === "darwin-arm64" },
  async () => {
    const dir = await temp("noprobe");
    try {
      const failing = "#!/bin/sh\nexit 1\n";
      const source = manifest({
        cpu: zip([["bin/ggen", failing, 0o755]]),
        cuda: zip([["bin/ggen", failing, 0o755]]),
      });
      await assert.rejects(
        resolveBinary({ binaryDir: dir, backend: "auto", manifest: source }),
        /no ggen backend for .* runs here/,
      );
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  },
);
