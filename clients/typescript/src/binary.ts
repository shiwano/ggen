import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import {
  access,
  chmod,
  mkdir,
  mkdtemp,
  open,
  readFile,
  readdir,
  rename,
  rm,
  writeFile,
} from "node:fs/promises";
import { homedir } from "node:os";
import { join } from "node:path";
import { Readable } from "node:stream";
import type { ReadableStream as WebReadableStream } from "node:stream/web";
import { GGenError } from "./errors.ts";
import { extractZip } from "./zip.ts";

export type GGenBackend = "cpu" | "cuda" | "rocm" | "vulkan" | "metal";

export interface Manifest {
  version: string;
  archives: Record<string, { url: string; sha256: string; size: number }>;
}

export interface GGenDownloadProgress {
  backend: GGenBackend;
  completed: number;
  total: number;
}

export interface BinaryOptions {
  binaryDir?: string | undefined;
  backend?: GGenBackend | "auto" | undefined;
  download?: boolean | undefined;
  onDownload?: ((progress: GGenDownloadProgress) => void) | undefined;
  manifest?: Manifest | undefined;
}

const AUTO_ORDER: readonly GGenBackend[] = ["cuda", "vulkan", "cpu"];
const BACKENDS: readonly GGenBackend[] = ["cpu", "cuda", "rocm", "vulkan", "metal"];

let embedded: Manifest | undefined;

export function manifest(): Manifest {
  embedded ??= JSON.parse(
    readFileSync(new URL("../manifest.json", import.meta.url), "utf8"),
  ) as Manifest;
  return embedded;
}

export function platform(): string {
  const os = { linux: "linux", darwin: "darwin", win32: "windows" }[process.platform as string];
  const arch = { x64: "x86_64", arm64: "arm64" }[process.arch as string];
  if (!os || !arch) {
    throw new GGenError(
      "BINARY_UNAVAILABLE",
      `unsupported platform ${process.platform}-${process.arch}`,
    );
  }
  return `${os}-${arch}`;
}

export function defaultBinaryDir(version: string): string {
  const env = (name: string) => process.env[name] || undefined;
  const cache =
    env("GGEN_CACHE_DIR") ?? join(env("XDG_CACHE_HOME") ?? join(homedir(), ".cache"), "ggen");
  return join(cache, "bin", version);
}

const ARCHIVE_DIGEST = ".archive-sha256";

function executable(binaryDir: string, backend: GGenBackend): string {
  return join(
    binaryDir,
    `${platform()}-${backend}`,
    "bin",
    process.platform === "win32" ? "ggen.exe" : "ggen",
  );
}

async function exists(path: string): Promise<boolean> {
  return access(path).then(
    () => true,
    () => false,
  );
}

/** Returns the `ggen` executable and its backend, downloading it unless `download` is false. */
export async function resolveBinary(
  options: BinaryOptions = {},
): Promise<{ path: string; backend: GGenBackend }> {
  return withBinary(options, async (binary) => binary);
}

/**
 * Calls `start` with the binary of each backend `options` allows, in order, until one succeeds.
 * Under `auto` a backend whose binary cannot be had or started falls through to the next.
 */
export async function withBinary<T>(
  options: BinaryOptions,
  start: (binary: { path: string; backend: GGenBackend }) => Promise<T>,
): Promise<T> {
  const source = options.manifest ?? manifest();
  const binaryDir = options.binaryDir ?? defaultBinaryDir(source.version);
  const download = options.download ?? true;
  const ensure = async (backend: GGenBackend) => {
    const path = executable(binaryDir, backend);
    if (await exists(path)) {
      const key = `${platform()}-${backend}`;
      const expected = source.archives[key]?.sha256;
      const recorded = await readFile(join(binaryDir, key, ARCHIVE_DIGEST), "utf8").catch(
        () => undefined,
      );
      if (expected && recorded && recorded.trim().toLowerCase() !== expected.toLowerCase()) {
        throw new GGenError(
          "BINARY_UNAVAILABLE",
          `${join(binaryDir, key)} holds another archive than the manifest of ${source.version}; remove it`,
        );
      }
      return path;
    }
    if (!download) {
      throw new GGenError("BINARY_UNAVAILABLE", `${path} not found and download is false`);
    }
    await install(source, binaryDir, backend, options.onDownload);
    return path;
  };
  const order =
    options.backend === undefined || options.backend === "auto"
      ? await detect(source, binaryDir, download, ensure)
      : [options.backend];
  const errors: unknown[] = [];
  for (const backend of order) {
    try {
      return await start({ path: await ensure(backend), backend });
    } catch (error) {
      errors.push(error);
    }
  }
  if (errors.length === 1) throw errors[0];
  const last = errors.at(-1);
  throw new GGenError(
    last instanceof GGenError ? last.code : "BINARY_UNAVAILABLE",
    order.map((backend, i) => `${backend}: ${(errors[i] as Error).message}`).join("; "),
    { cause: last },
  );
}

async function detect(
  source: Manifest,
  binaryDir: string,
  download: boolean,
  ensure: (backend: GGenBackend) => Promise<string>,
): Promise<GGenBackend[]> {
  const key = platform();
  if (key === "darwin-arm64") return ["metal"];
  const present = (await readdir(binaryDir).catch(() => [] as string[]))
    .filter((name) => name.startsWith(`${key}-`))
    .map((name) => name.slice(key.length + 1) as GGenBackend)
    .filter((b) => BACKENDS.includes(b));
  const installed: GGenBackend[] = [];
  for (const b of present) if (await exists(executable(binaryDir, b))) installed.push(b);
  const candidates = AUTO_ORDER.filter(
    (b) => installed.includes(b) || (download && `${key}-${b}` in source.archives),
  );
  if (candidates.length === 0) {
    const where = download ? `${binaryDir} or the manifest of ${source.version}` : binaryDir;
    const rocm = installed.includes("rocm") ? '; pass backend: "rocm" to use rocm' : "";
    throw new GGenError("BINARY_UNAVAILABLE", `no ggen binary for ${key} in ${where}${rocm}`);
  }
  if (candidates.length === 1 && candidates[0] === "cpu") return ["cpu"];
  const probes = [
    ...candidates.filter((b) => b === "cpu"),
    ...candidates.filter((b) => b !== "cpu" && installed.includes(b)),
    ...candidates.filter((b) => b !== "cpu" && !installed.includes(b)),
  ];
  const failures: string[] = [];
  for (const probe of probes) {
    let available: Set<string>;
    try {
      available = await devices(await ensure(probe));
    } catch (error) {
      failures.push(`${probe}: ${(error as Error).message}`);
      continue;
    }
    const usable = candidates.filter((b) => available.has(b));
    if (usable.length > 0) return usable;
    failures.push(`${probe}: none of ${candidates.join(", ")} has a device`);
    break;
  }
  if (candidates.includes("cpu")) return ["cpu"];
  throw new GGenError(
    "BINARY_UNAVAILABLE",
    `no ggen backend for ${key} runs here (${failures.join("; ")})`,
  );
}

async function devices(binary: string): Promise<Set<string>> {
  const child = spawn(binary, ["devices"], {
    stdio: ["ignore", "pipe", "pipe"],
    windowsHide: true,
  });
  let stdout = "";
  let stderr = "";
  child.stdout.setEncoding("utf8").on("data", (chunk: string) => (stdout += chunk));
  child.stderr.setEncoding("utf8").on("data", (chunk: string) => (stderr += chunk));
  const code = await new Promise<number | null>((resolve, reject) => {
    child.once("error", reject);
    child.once("close", resolve);
  }).catch((cause: unknown) => {
    throw new GGenError("PROCESS_EXITED", `${binary} devices: ${String(cause)}`, { cause });
  });
  if (code !== 0) {
    throw new GGenError("PROCESS_EXITED", `${binary} devices exited with ${code}`, {
      stderr: stderr.slice(-8192),
    });
  }
  const { devices } = JSON.parse(stdout) as { devices: { backend: string }[] };
  return new Set(devices.map((device) => device.backend));
}

async function install(
  source: Manifest,
  binaryDir: string,
  backend: GGenBackend,
  onDownload: BinaryOptions["onDownload"],
): Promise<void> {
  const key = `${platform()}-${backend}`;
  const entry = source.archives[key];
  if (!entry) {
    throw new GGenError(
      "BINARY_UNAVAILABLE",
      `no archive for ${key} in the manifest of ${source.version}`,
    );
  }
  const dest = join(binaryDir, key);
  await mkdir(binaryDir, { recursive: true });
  const temp = await mkdtemp(join(binaryDir, `.${key}-`));
  try {
    const archive = join(temp, "archive.zip");
    try {
      await fetchArchive(entry, archive, (completed) =>
        onDownload?.({ backend, completed, total: entry.size }),
      );
      await extractZip(archive, join(temp, key));
    } catch (cause) {
      if (cause instanceof GGenError) throw cause;
      throw new GGenError("BINARY_UNAVAILABLE", `${entry.url}: ${String(cause)}`, { cause });
    }
    if (!(await exists(executable(temp, backend)))) {
      throw new GGenError("BINARY_UNAVAILABLE", `${entry.url}: no ggen executable in the archive`);
    }
    if (process.platform !== "win32") await chmod(executable(temp, backend), 0o755);
    await writeFile(join(temp, key, ARCHIVE_DIGEST), `${entry.sha256}\n`);
    await rename(join(temp, key), dest).catch(async (cause: unknown) => {
      if (!(await exists(executable(binaryDir, backend)))) {
        throw new GGenError(
          "BINARY_UNAVAILABLE",
          `${dest} exists without the ggen executable; remove it (${String(cause)})`,
          { cause },
        );
      }
      const recorded = await readFile(join(dest, ARCHIVE_DIGEST), "utf8").catch(() => "");
      if (recorded.trim().toLowerCase() !== entry.sha256.toLowerCase()) {
        throw new GGenError(
          "BINARY_UNAVAILABLE",
          `${dest} holds another archive than ${entry.url}; remove it`,
          { cause },
        );
      }
    });
  } finally {
    await rm(temp, { recursive: true, force: true });
  }
}

async function fetchArchive(
  entry: Manifest["archives"][string],
  path: string,
  progress: (completed: number) => void,
): Promise<void> {
  const response = await fetch(entry.url);
  if (!response.ok || !response.body) {
    throw new GGenError("BINARY_UNAVAILABLE", `${entry.url}: HTTP ${response.status}`);
  }
  const hash = createHash("sha256");
  const file = await open(path, "w");
  let completed = 0;
  try {
    for await (const chunk of Readable.fromWeb(response.body as WebReadableStream<Uint8Array>)) {
      hash.update(chunk as Buffer);
      await file.write(chunk as Buffer);
      completed += (chunk as Buffer).byteLength;
      progress(completed);
    }
  } finally {
    await file.close();
  }
  const digest = hash.digest("hex");
  if (digest !== entry.sha256.toLowerCase()) {
    throw new GGenError(
      "BINARY_UNAVAILABLE",
      `${entry.url}: SHA-256 ${digest} does not match ${entry.sha256}`,
    );
  }
}
