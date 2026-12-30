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

export const BACKENDS: readonly GGenBackend[] = ["cpu", "cuda", "rocm", "vulkan", "metal"];

export const RELEASES = "https://github.com/shiwano/ggen/releases/download";
export const MANIFEST = "manifest.json";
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
export async function savedManifest(
  binaryDir: string,
  version: string,
): Promise<Manifest | undefined> {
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
export function releaseManifest(
  binaryDir: string,
  version: string,
  releases: string,
): Promise<Manifest> {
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
export async function pruneVersions(root: string, version: string): Promise<void> {
  const entries = await readdir(root, { withFileTypes: true }).catch(() => []);
  await Promise.all(
    entries
      .filter((e) => e.isDirectory() && e.name !== version && VERSION.test(e.name))
      .map((e) => rm(join(root, e.name), { recursive: true, force: true }).catch(() => {})),
  );
}

const ABANDONED_MS = 60 * 60 * 1000;

/** Removes the temporary directories of downloads to `binaryDir` that wrote nothing for an hour, ignoring a failure. */
export async function removeAbandoned(binaryDir: string): Promise<void> {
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

export const ARCHIVE_DIGEST = ".archive-sha256";

export function executable(binaryDir: string, backend: GGenBackend): string {
  return join(
    binaryDir,
    `${platform()}-${backend}`,
    "bin",
    process.platform === "win32" ? "ggen.exe" : "ggen",
  );
}

export async function exists(path: string): Promise<boolean> {
  return access(path).then(
    () => true,
    () => false,
  );
}

export async function checkVersion(binary: string, version: string): Promise<void> {
  const output = await run(binary, ["--version"]);
  const actual = output.trim().split(/\s+/).at(-1);
  if (actual !== version) {
    throw new GGenError(
      "BINARY_UNAVAILABLE",
      `${binary} is ggen ${actual}, not ${version}; use another binaryDir`,
    );
  }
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

export async function devices(binary: string): Promise<GGenDevice[]> {
  return parseDevices(await run(binary, ["devices"]));
}

export async function probeDevices(probe: string): Promise<GGenDevice[]> {
  return parseDevices(await run(probe, []));
}

function parseDevices(text: string): GGenDevice[] {
  let devices: unknown;
  try {
    devices = (JSON.parse(text) as { devices?: unknown } | null)?.devices;
  } catch {}
  if (!Array.isArray(devices) || !devices.every(isObject)) {
    throw new GGenError("BINARY_UNAVAILABLE", "no devices in the output");
  }
  return devices as GGenDevice[];
}

export function probePath(binaryDir: string, entry: ManifestEntry): string {
  const name = entry.sha256.toLowerCase() + (process.platform === "win32" ? ".exe" : "");
  return join(binaryDir, `${platform()}-probe`, name);
}

/** Downloads `ggen-probe` unless it is there. */
export async function ensureProbe(binaryDir: string, entry: ManifestEntry): Promise<string> {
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

export async function install(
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

/** What `onDownload` threw, which ends the resolution as it is. */
export class HandlerFailure {
  readonly thrown: unknown;
  constructor(thrown: unknown) {
    this.thrown = thrown;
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
