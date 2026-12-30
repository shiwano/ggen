import { spawn } from "node:child_process";
import { createHash, randomUUID } from "node:crypto";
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
  stat,
  writeFile,
} from "node:fs/promises";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { GGenError } from "./errors.ts";
import { fromDetail } from "./session.ts";
import { SERVER_VERSION } from "./version.ts";
import { extractZip } from "./zip.ts";

export type GGenBackend = "cpu" | "cuda" | "rocm" | "vulkan" | "metal";
export type GGenPlatform = "linux-x86_64" | "linux-arm64" | "windows-x86_64" | "darwin-arm64";

interface ManifestEntry {
  url: string;
  sha256: string;
  size: number;
}

export interface Manifest {
  version: string;
  archives: Record<string, ManifestEntry>;
  /** `ggen-probe` by platform. */
  probes?: Record<string, ManifestEntry> | undefined;
}

export interface GGenDevice {
  backend: GGenBackend;
  index: number;
  name: string;
  /** Bytes. */
  memoryTotal: number;
}

export interface GGenDownloadProgress {
  backend: GGenBackend;
  completed: number;
  total: number;
}

export interface BinaryOptions {
  binaryDir?: string | undefined;
  pruneBinaries?: boolean | undefined;
  backend?: GGenBackend | "auto" | undefined;
  download?: boolean | undefined;
  onDownload?: ((progress: GGenDownloadProgress) => void) | undefined;
  /** Where the release manifests are: `<releases>/v<version>/manifest.json`. */
  releases?: string | undefined;
  /** Milliseconds a download may receive nothing. */
  idleTimeout?: number | undefined;
}

const AUTO_ORDER: readonly GGenBackend[] = ["cuda", "rocm", "vulkan", "cpu"];
const BACKENDS: readonly GGenBackend[] = ["cpu", "cuda", "rocm", "vulkan", "metal"];

const RELEASES = "https://github.com/shiwano/ggen/releases/download";
const MANIFEST = "manifest.json";
const fetching = new Map<string, Promise<Manifest>>();

function parseManifest(text: string, origin: string): Manifest {
  const manifest = JSON.parse(text) as Manifest;
  if (
    typeof manifest?.version !== "string" ||
    !isObject(manifest.archives) ||
    (manifest.probes !== undefined && !isObject(manifest.probes))
  ) {
    throw new Error(`${origin}: not a manifest`);
  }
  for (const [key, entry] of [
    ...Object.entries(manifest.archives),
    ...Object.entries(manifest.probes ?? {}),
  ]) {
    if (
      !isObject(entry) ||
      typeof entry.sha256 !== "string" ||
      typeof entry.url !== "string" ||
      !/^[0-9a-f]{64}$/i.test(entry.sha256) ||
      !(entry.size > 0) ||
      !/^https?:\/\//.test(entry.url)
    ) {
      throw new Error(`${origin}: invalid entry ${key}`);
    }
  }
  return manifest;
}

function isObject(value: unknown): boolean {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** `<binaryDir>/manifest.json`, unless it is absent or unreadable; one of another version is refused. */
async function savedManifest(binaryDir: string, version: string): Promise<Manifest | undefined> {
  const path = join(binaryDir, MANIFEST);
  const text = await readFile(path, "utf8").catch(() => undefined);
  if (text === undefined) return undefined;
  let manifest: Manifest;
  try {
    manifest = parseManifest(text, path);
  } catch {
    return undefined;
  }
  if (manifest.version !== version) {
    throw new GGenError(
      "BINARY_UNAVAILABLE",
      `${binaryDir} holds the binaries of ggen ${manifest.version}, not ${version}; use another binaryDir`,
    );
  }
  return manifest;
}

/** The manifest of the release of `version`, saved as `<binaryDir>/manifest.json` when none is there. */
function releaseManifest(binaryDir: string, version: string, releases: string): Promise<Manifest> {
  const key = `${binaryDir}\0${version}\0${releases}`;
  let pending = fetching.get(key);
  if (!pending) {
    pending = (async () => {
      const url = `${releases}/v${version}/${MANIFEST}`;
      let text: string;
      let manifest: Manifest;
      try {
        const response = await fetch(url);
        if (!response.ok) throw new Error(`HTTP ${response.status}`);
        text = await response.text();
        manifest = parseManifest(text, url);
        if (manifest.version !== version) {
          throw new Error(`version ${manifest.version}, expected ${version}`);
        }
      } catch (cause) {
        throw new GGenError("BINARY_UNAVAILABLE", `${url}: ${String(cause)}`, { cause });
      }
      await save(binaryDir, text);
      await savedManifest(binaryDir, version);
      return manifest;
    })();
    fetching.set(key, pending);
    const settled = () => fetching.delete(key);
    pending.then(settled, settled);
  }
  return pending;
}

/** Writes `text` as `<binaryDir>/manifest.json` unless a readable one is there. */
async function save(binaryDir: string, text: string): Promise<void> {
  const path = join(binaryDir, MANIFEST);
  const current = await readFile(path, "utf8").catch(() => undefined);
  if (current !== undefined && readable(current)) return;
  await mkdir(binaryDir, { recursive: true });
  const temp = join(binaryDir, `.${MANIFEST}.${randomUUID()}`);
  await writeFile(temp, text);
  await rename(temp, path);
}

function readable(text: string): boolean {
  try {
    parseManifest(text, MANIFEST);
    return true;
  } catch {
    return false;
  }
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

export function defaultBinaryDir(): string {
  const env = (name: string) => process.env[name] || undefined;
  return (
    env("GGEN_BINARY_DIR") ??
    join(env("XDG_CACHE_HOME") ?? join(homedir(), ".cache"), "ggen", "bin")
  );
}

const VERSION = /^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.+-]+)?$/;

/** Removes the directories of the other versions in `root`, ignoring a failure to remove one. */
async function pruneVersions(root: string, version: string): Promise<void> {
  const entries = await readdir(root, { withFileTypes: true }).catch(() => []);
  await Promise.all(
    entries
      .filter((e) => e.isDirectory() && e.name !== version && VERSION.test(e.name))
      .map((e) => rm(join(root, e.name), { recursive: true, force: true }).catch(() => {})),
  );
}

const ABANDONED_MS = 60 * 60 * 1000;

/** Removes the temporary directories of downloads to `binaryDir` that wrote nothing for an hour, ignoring a failure. */
async function removeAbandoned(binaryDir: string): Promise<void> {
  const entries = await readdir(binaryDir, { withFileTypes: true }).catch(() => []);
  const modified = (path: string) => stat(path).then((s) => s.mtimeMs);
  await Promise.all(
    entries
      .filter((e) => e.isDirectory() && e.name.startsWith(`.${platform()}-`))
      .map(async (e) => {
        const dir = join(binaryDir, e.name);
        const archive = await modified(join(dir, "archive.zip")).catch(() => 0);
        const last = Math.max(await modified(dir), archive);
        if (Date.now() - last > ABANDONED_MS) await rm(dir, { recursive: true, force: true });
      })
      .map((removed) => removed.catch(() => {})),
  );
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
  return atEdge(options, () => locate(options));
}

/**
 * `ggen devices`, run by the first binary in `binaryDir` that runs, the fallback's first,
 * else by `ggen-probe`, else, when the manifest has none for the platform,
 * by the downloaded fallback: Metal on macOS arm64, CPU elsewhere.
 */
export function listDevices(options: BinaryOptions = {}): Promise<GGenDevice[]> {
  return atEdge(options, () => findDevices(options));
}

async function findDevices(options: BinaryOptions): Promise<GGenDevice[]> {
  const version = SERVER_VERSION;
  const binaryDir = join(options.binaryDir ?? defaultBinaryDir(), version);
  const fallback: GGenBackend = platform() === "darwin-arm64" ? "metal" : "cpu";
  const installed: GGenBackend[] = [];
  for (const b of [fallback, ...BACKENDS.filter((b) => b !== fallback)]) {
    if (await exists(executable(binaryDir, b))) installed.push(b);
  }
  const errors: unknown[] = [];
  for (const backend of installed) {
    try {
      return await devices((await locate({ ...options, backend, download: false })).path);
    } catch (error) {
      errors.push(error);
    }
  }
  const tried: string[] = [...installed];
  const download = options.download !== false;
  const source =
    (await savedManifest(binaryDir, version).catch(() => undefined)) ??
    (download
      ? await releaseManifest(binaryDir, version, options.releases ?? RELEASES).catch(
          () => undefined,
        )
      : undefined);
  const probe = source?.probes?.[platform()];
  if (probe && (download || (await exists(probePath(binaryDir, probe))))) {
    tried.push("ggen-probe");
    try {
      return await probeDevices(await ensureProbe(binaryDir, probe));
    } catch (error) {
      errors.push(error);
    }
  }
  if (!probe && download && !installed.includes(fallback)) {
    tried.push(fallback);
    try {
      return await devices((await locate({ ...options, backend: fallback })).path);
    } catch (error) {
      if (error instanceof HandlerFailure) throw error;
      errors.push(error);
    }
  }
  if (errors.length === 1) throw errors[0];
  if (errors.length === 0) {
    throw new GGenError(
      "BINARY_UNAVAILABLE",
      `no ggen binary for ${platform()} in ${binaryDir} and download is false`,
    );
  }
  const last = errors.at(-1);
  throw new GGenError(
    last instanceof GGenError ? last.code : "BINARY_UNAVAILABLE",
    tried.map((backend, i) => `${backend}: ${(errors[i] as Error).message}`).join("; "),
    { cause: last },
  );
}

/**
 * Calls `start` with the binary of the backend `options` names, or under `auto` of the first
 * of cuda, rocm, vulkan and cpu that the devices report.
 */
export async function withBinary<T>(
  options: BinaryOptions,
  start: (binary: { path: string; backend: GGenBackend }) => Promise<T>,
): Promise<T> {
  return start(await resolveBinary(options));
}

/** Runs `call`, giving what `onDownload` threw as it is and any other failure as a `GGenError`. */
async function atEdge<T>(options: BinaryOptions, call: () => Promise<T>): Promise<T> {
  try {
    return await call();
  } catch (error) {
    if (error instanceof HandlerFailure) throw error.thrown;
    if (error instanceof GGenError) throw error;
    const binaryDir = join(options.binaryDir ?? defaultBinaryDir(), SERVER_VERSION);
    const message = error instanceof Error ? error.message : String(error);
    throw new GGenError("BINARY_UNAVAILABLE", `${binaryDir}: ${message}`, { cause: error });
  }
}

/** What `onDownload` threw, which ends the resolution as it is. */
class HandlerFailure {
  readonly thrown: unknown;
  constructor(thrown: unknown) {
    this.thrown = thrown;
  }
}

async function locate(options: BinaryOptions): Promise<{ path: string; backend: GGenBackend }> {
  if (
    options.backend !== undefined &&
    options.backend !== "auto" &&
    !BACKENDS.includes(options.backend)
  ) {
    throw new GGenError("INPUT_INVALID", `backend: one of auto, ${BACKENDS.join(", ")}`, {
      field: "backend",
    });
  }
  const version = SERVER_VERSION;
  const root = options.binaryDir ?? defaultBinaryDir();
  const binaryDir = join(root, version);
  const download = options.download ?? true;
  if (download) await removeAbandoned(binaryDir);
  const known = () => savedManifest(binaryDir, version);
  let pending: Promise<Manifest> | undefined;
  const merged = (): Promise<Manifest> => {
    pending ??= (async () => {
      const release = await releaseManifest(binaryDir, version, options.releases ?? RELEASES);
      const saved = await savedManifest(binaryDir, version);
      return {
        version,
        archives: { ...release.archives, ...saved?.archives },
        probes: { ...release.probes, ...saved?.probes },
      };
    })();
    pending.catch(() => (pending = undefined));
    return pending;
  };
  const ensure = async (backend: GGenBackend) => {
    const path = executable(binaryDir, backend);
    if (await exists(path)) {
      const key = `${platform()}-${backend}`;
      const expected = (await known())?.archives[key]?.sha256;
      const recorded = await readFile(join(binaryDir, key, ARCHIVE_DIGEST), "utf8").catch(
        () => undefined,
      );
      if (!expected || !recorded) {
        await checkVersion(path, version);
      } else if (recorded.trim().toLowerCase() !== expected.toLowerCase()) {
        throw new GGenError(
          "BINARY_UNAVAILABLE",
          `${join(binaryDir, key)} holds another archive than the manifest of ${version}; remove it`,
        );
      }
      return path;
    }
    if (!download) {
      throw new GGenError("BINARY_UNAVAILABLE", `${path} not found and download is false`);
    }
    const local = await known();
    const key = `${platform()}-${backend}`;
    const source = local && key in local.archives ? local : await merged();
    await install(source, binaryDir, backend, options);
    if (options.pruneBinaries !== false) await pruneVersions(root, version);
    return path;
  };
  let backend: GGenBackend;
  if (options.backend !== undefined && options.backend !== "auto") {
    backend = options.backend;
  } else {
    const plan = (remote: boolean) =>
      detect(known, merged, version, binaryDir, download, ensure, remote);
    let chosen: Awaited<ReturnType<typeof plan>>;
    try {
      chosen = await plan(false);
    } catch (error) {
      if (!download || error instanceof HandlerFailure) throw error;
      chosen = await plan(true);
    }
    if (chosen.missing) {
      await merged();
      chosen = await plan(true);
    }
    backend = chosen.backend;
  }
  return { path: await ensure(backend), backend };
}

async function detect(
  known: () => Promise<Manifest | undefined>,
  merged: () => Promise<Manifest>,
  version: string,
  binaryDir: string,
  download: boolean,
  ensure: (backend: GGenBackend) => Promise<string>,
  remote: boolean,
): Promise<{ backend: GGenBackend; missing?: boolean }> {
  const key = platform();
  if (key === "darwin-arm64") return { backend: "metal" };
  const present = (await readdir(binaryDir).catch(() => [] as string[]))
    .filter((name) => name.startsWith(`${key}-`))
    .map((name) => name.slice(key.length + 1) as GGenBackend)
    .filter((b) => BACKENDS.includes(b));
  const installed: GGenBackend[] = [];
  for (const b of present) if (await exists(executable(binaryDir, b))) installed.push(b);
  let source: Manifest | undefined;
  let unreachable = "";
  let consulted = false;
  if (download) {
    const local = await known();
    if (!remote && local) {
      source = local;
    } else if (remote || !AUTO_ORDER.some((b) => installed.includes(b))) {
      consulted = true;
      try {
        source = await merged();
      } catch (error) {
        unreachable = ` (${(error as Error).message})`;
      }
    }
  }
  const archives = source?.archives ?? {};
  const candidates = AUTO_ORDER.filter((b) => installed.includes(b) || `${key}-${b}` in archives);
  if (candidates.length === 0) {
    const where = download ? `${binaryDir} or the manifest of ${version}` : binaryDir;
    throw new GGenError(
      "BINARY_UNAVAILABLE",
      `no ggen binary for ${key} in ${where}${unreachable}`,
    );
  }
  if ((consulted || !download) && candidates.length === 1 && candidates[0] === "cpu") {
    return { backend: "cpu" };
  }
  const order = [
    ...candidates.filter((b) => b === "cpu"),
    ...candidates.filter((b) => b !== "cpu" && installed.includes(b)),
    ...candidates.filter((b) => b !== "cpu" && !installed.includes(b)),
  ];
  const probe = source?.probes?.[key];
  const listers = order
    .filter((b) => !probe || installed.includes(b))
    .map((b) => ({
      name: b as string,
      list: async () => devices(await ensure(b)),
    }));
  if (probe && order.some((b) => !installed.includes(b))) {
    listers.push({
      name: "ggen-probe",
      list: async () => probeDevices(await ensureProbe(binaryDir, probe)),
    });
  }
  const failures: string[] = [];
  for (const { name, list } of listers) {
    let available: Set<string>;
    try {
      available = new Set((await list()).map((device) => device.backend));
    } catch (error) {
      if (error instanceof HandlerFailure) throw error;
      failures.push(`${name}: ${(error as Error).message}`);
      continue;
    }
    const usable = candidates.filter((b) => available.has(b));
    const better = AUTO_ORDER.slice(0, AUTO_ORDER.indexOf(usable[0]!));
    const missing =
      download &&
      !consulted &&
      better.some(
        (b) => available.has(b) && !installed.includes(b) && !(`${key}-${b}` in archives),
      );
    if (usable.length > 0) return { backend: usable[0]!, missing };
    failures.push(`${name}: none of ${candidates.join(", ")} has a device`);
    break;
  }
  throw new GGenError(
    "BINARY_UNAVAILABLE",
    `no ggen backend for ${key} runs here (${failures.join("; ")})`,
  );
}

async function checkVersion(binary: string, version: string): Promise<void> {
  const output = await run(binary, ["--version"]);
  const actual = output.trim().split(/\s+/).at(-1);
  if (actual !== version) {
    throw new GGenError(
      "BINARY_UNAVAILABLE",
      `${binary} is ggen ${actual}, not ${version}; use another binaryDir`,
    );
  }
}

/** `ggen bundle`, run by the binary `runner` resolves, with the release manifest of this version. */
export async function placeBinaries(
  runner: BinaryOptions,
  target: { platform: string; backends: readonly GGenBackend[]; binaryDir: string },
  signal?: AbortSignal,
): Promise<void> {
  const manifest = `${runner.releases ?? RELEASES}/v${SERVER_VERSION}/${MANIFEST}`;
  const args = ["bundle", "--binary-dir", target.binaryDir, "--platform", target.platform];
  for (const backend of target.backends) args.push("--backend", backend);
  args.push("--manifest", manifest);
  await withBinary(runner, async ({ path }) => {
    try {
      await run(path, args, { signal });
    } catch (error) {
      if (signal?.aborted) throw signal.reason;
      if (error instanceof GGenError && error.stderr !== undefined) {
        const last = error.stderr
          .trim()
          .split("\n")
          .at(-1)!
          .replace(/^Error: /, "");
        throw new GGenError("BINARY_UNAVAILABLE", last || error.message, {
          stderr: error.stderr,
          cause: error,
        });
      }
      throw error;
    }
  });
}

/** Runs `binary` and gives its stdout, or the error it printed there. */
export async function run(
  binary: string,
  args: string[],
  options: { env?: NodeJS.ProcessEnv; signal?: AbortSignal } = {},
): Promise<string> {
  const child = spawn(binary, args, {
    env: options.env,
    stdio: ["ignore", "pipe", "pipe"],
    windowsHide: true,
    signal: options.signal,
  });
  let stdout = "";
  let stderr = "";
  child.stdout.setEncoding("utf8").on("data", (chunk: string) => (stdout += chunk));
  child.stderr.setEncoding("utf8").on("data", (chunk: string) => (stderr += chunk));
  const command = `${binary} ${args.join(" ")}`;
  const code = await new Promise<number | null>((resolve, reject) => {
    child.once("error", reject);
    child.once("close", resolve);
  }).catch((cause: unknown) => {
    throw new GGenError("PROCESS_EXITED", `${command}: ${String(cause)}`, { cause });
  });
  if (code === 0) return stdout;
  stderr = stderr.slice(-8192);
  let printed: { error?: Parameters<typeof fromDetail>[0] } | undefined;
  try {
    printed = JSON.parse(stdout) as typeof printed;
  } catch {}
  if (printed?.error) throw fromDetail(printed.error, { stderr });
  throw new GGenError("PROCESS_EXITED", `${command} exited with ${code}`, { stderr });
}

async function devices(binary: string): Promise<GGenDevice[]> {
  return parseDevices(await run(binary, ["devices"]));
}

async function probeDevices(probe: string): Promise<GGenDevice[]> {
  return parseDevices(await run(probe, []));
}

function parseDevices(text: string): GGenDevice[] {
  let devices: unknown;
  try {
    devices = (JSON.parse(text) as { devices?: unknown } | null)?.devices;
  } catch {}
  if (!Array.isArray(devices)) {
    throw new GGenError("BINARY_UNAVAILABLE", "no devices in the output");
  }
  return devices as GGenDevice[];
}

function probePath(binaryDir: string, entry: ManifestEntry): string {
  const name = entry.sha256.toLowerCase() + (process.platform === "win32" ? ".exe" : "");
  return join(binaryDir, `${platform()}-probe`, name);
}

/** Downloads `ggen-probe` unless it is there. */
async function ensureProbe(binaryDir: string, entry: ManifestEntry): Promise<string> {
  const path = probePath(binaryDir, entry);
  if (await exists(path)) return path;
  const dir = dirname(path);
  await mkdir(dir, { recursive: true });
  const temp = join(dir, `.${randomUUID()}`);
  try {
    await fetchArchive(entry, temp, () => {}).catch((cause: unknown) => {
      if (cause instanceof GGenError) throw cause;
      throw new GGenError("BINARY_UNAVAILABLE", `${entry.url}: ${String(cause)}`, { cause });
    });
    if (process.platform !== "win32") await chmod(temp, 0o755);
    await rename(temp, path).catch(async (cause: unknown) => {
      if (!(await exists(path))) throw cause;
    });
  } finally {
    await rm(temp, { force: true });
  }
  return path;
}

async function install(
  source: Manifest,
  binaryDir: string,
  backend: GGenBackend,
  { onDownload, idleTimeout }: BinaryOptions,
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
      await fetchArchive(
        entry,
        archive,
        (completed) => {
          try {
            onDownload?.({ backend, completed, total: entry.size });
          } catch (error) {
            throw new HandlerFailure(error);
          }
        },
        idleTimeout,
      );
      await extractZip(archive, join(temp, key));
    } catch (cause) {
      if (cause instanceof GGenError || cause instanceof HandlerFailure) throw cause;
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

const DOWNLOAD_INTERVAL_MS = 250;
const IDLE_TIMEOUT_MS = 60_000;

async function fetchArchive(
  entry: ManifestEntry,
  path: string,
  progress: (completed: number) => void,
  idleTimeout: number = IDLE_TIMEOUT_MS,
): Promise<void> {
  const idle = new AbortController();
  const read = async <T>(next: Promise<T>): Promise<T> => {
    const expire = () => idle.abort(new Error(`no data for ${idleTimeout} ms`));
    const timer = setTimeout(expire, idleTimeout);
    try {
      return await next;
    } finally {
      clearTimeout(timer);
    }
  };
  const response = await read(fetch(entry.url, { signal: idle.signal }));
  if (!response.ok || !response.body) {
    throw new GGenError("BINARY_UNAVAILABLE", `${entry.url}: HTTP ${response.status}`);
  }
  const hash = createHash("sha256");
  const file = await open(path, "w");
  let completed = 0;
  let reported = -Infinity;
  let reportedBytes = 0;
  try {
    const body = response.body.getReader();
    for (;;) {
      const { done, value: chunk } = await read(body.read());
      if (done) break;
      hash.update(chunk);
      await file.write(chunk);
      completed += chunk.byteLength;
      const now = performance.now();
      if (now - reported >= DOWNLOAD_INTERVAL_MS) {
        reported = now;
        reportedBytes = completed;
        progress(completed);
      }
    }
    if (reportedBytes !== completed) progress(completed);
  } finally {
    idle.abort();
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
