import { readFile } from "node:fs/promises";
import { join } from "node:path";
import {
  ARCHIVE_DIGEST,
  BACKENDS,
  type BinaryOptions,
  checkVersion,
  defaultBinaryDir,
  devices,
  ensureProbe,
  executable,
  exists,
  type GGenBackend,
  type GGenDevice,
  HandlerFailure,
  install,
  type Manifest,
  MANIFEST,
  platform,
  probeDevices,
  probePath,
  pruneVersions,
  RELEASES,
  releaseManifest,
  removeAbandoned,
  run,
  savedManifest,
} from "./binary.ts";
import { GGenError } from "./errors.ts";
import { SERVER_VERSION } from "./version.ts";

export interface ResolvedBinary {
  path: string;
  backend: GGenBackend;
}

/** Returns the `ggen` executable and its backend, downloading it unless `download` is false. */
export function resolveBinary(options: BinaryOptions = {}): Promise<ResolvedBinary> {
  return atEdge(options, () => new Resolver(options).resolve());
}

/**
 * `ggen devices`, run by the first binary in `binaryDir` that runs, the fallback's first,
 * else by `ggen-probe`, else, when the manifest has none for the platform,
 * by the downloaded fallback: Metal on macOS arm64, CPU elsewhere.
 */
export function listDevices(options: BinaryOptions = {}): Promise<GGenDevice[]> {
  return atEdge(options, () => new Resolver(options).findDevices());
}

/**
 * Calls `start` with the binary of the backend `options` names, or under `auto` of the first
 * of cuda, rocm, vulkan and cpu that the devices report.
 */
export async function withBinary<T>(
  options: BinaryOptions,
  start: (binary: ResolvedBinary) => Promise<T>,
): Promise<T> {
  return start(await resolveBinary(options));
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

/** Runs `call`, giving what `onDownload` threw as it is and any other failure as a `GGenError`. */
async function atEdge<T>(options: BinaryOptions, call: () => Promise<T>): Promise<T> {
  try {
    return await call();
  } catch (error) {
    if (error instanceof HandlerFailure) throw error.thrown;
    if (error instanceof GGenError) throw error;
    const binaryDir = join(options.binaryDir ?? defaultBinaryDir(), SERVER_VERSION);
    throw new GGenError("BINARY_UNAVAILABLE", `${binaryDir}: ${message(error)}`, { cause: error });
  }
}

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

const AUTO_ORDER: readonly GGenBackend[] = ["cuda", "rocm", "vulkan", "cpu"];

/** A program that lists the devices. */
interface Lister {
  name: string;
  list(): Promise<GGenDevice[]>;
}

interface ListerFailure {
  name: string;
  error: unknown;
}

/** The devices of the first of `listers` that runs, with its name; `failures` gets those before it. */
async function firstDevices(
  listers: readonly Lister[],
  failures: ListerFailure[],
): Promise<{ name: string; devices: GGenDevice[] } | undefined> {
  for (const { name, list } of listers) {
    try {
      return { name, devices: await list() };
    } catch (error) {
      if (error instanceof HandlerFailure) throw error;
      failures.push({ name, error });
    }
  }
  return undefined;
}

function describe(failures: readonly ListerFailure[]): string {
  return failures.map(({ name, error }) => `${name}: ${message(error)}`).join("; ");
}

/** The manifest `auto` chooses with. */
interface Source {
  manifest?: Manifest | undefined;
  /** Whether the release's manifest was asked for. */
  consulted: boolean;
  /** Why the release's manifest is missing. */
  unreachable?: unknown;
}

interface Choice {
  backend: GGenBackend;
  /** Whether the devices report a better backend that only the release's manifest may have. */
  missing: boolean;
}

/** One resolution of the binary, or of the devices, in `<binaryDir>/<version>`. */
class Resolver {
  readonly #options: BinaryOptions;
  readonly #root: string;
  readonly #dir: string;
  readonly #download: boolean;
  readonly #platform = platform();
  #release: Promise<Manifest> | undefined;

  constructor(options: BinaryOptions) {
    this.#options = options;
    this.#root = options.binaryDir ?? defaultBinaryDir();
    this.#dir = join(this.#root, SERVER_VERSION);
    this.#download = options.download ?? true;
  }

  async resolve(): Promise<ResolvedBinary> {
    const { backend = "auto" } = this.#options;
    if (backend !== "auto" && !BACKENDS.includes(backend)) {
      throw new GGenError("INPUT_INVALID", `backend: one of auto, ${BACKENDS.join(", ")}`, {
        field: "backend",
      });
    }
    if (this.#download) await removeAbandoned(this.#dir);
    const resolved = backend === "auto" ? await this.#auto() : backend;
    return { path: await this.#ensure(resolved), backend: resolved };
  }

  async findDevices(): Promise<GGenDevice[]> {
    const fallback: GGenBackend = this.#platform === "darwin-arm64" ? "metal" : "cpu";
    const order = [fallback, ...BACKENDS.filter((b) => b !== fallback)];
    const installed = await this.#installed(order);
    const failures: ListerFailure[] = [];
    const found =
      (await firstDevices(
        installed.map((backend) => this.#resolvedLister(backend, false)),
        failures,
      )) ?? (await firstDevices(await this.#downloadedListers(fallback, installed), failures));
    if (found) return found.devices;
    const last = failures.at(-1);
    if (!last) {
      throw new GGenError(
        "BINARY_UNAVAILABLE",
        `no ggen binary for ${this.#platform} in ${this.#dir} and download is false`,
      );
    }
    if (failures.length === 1) throw last.error;
    const code = last.error instanceof GGenError ? last.error.code : "BINARY_UNAVAILABLE";
    throw new GGenError(code, describe(failures), { cause: last.error });
  }

  /** What lists the devices when no installed binary does. */
  async #downloadedListers(
    fallback: GGenBackend,
    installed: readonly GGenBackend[],
  ): Promise<Lister[]> {
    const saved = await this.#saved().catch(() => undefined);
    const manifest =
      saved ?? (this.#download ? await this.#fetched().catch(() => undefined) : undefined);
    const probe = manifest?.probes?.[this.#platform];
    if (probe) {
      const usable = this.#download || (await exists(probePath(this.#dir, probe)));
      return usable ? [this.#probeLister(probe)] : [];
    }
    if (!this.#download || installed.includes(fallback)) return [];
    return [this.#resolvedLister(fallback, true)];
  }

  async #auto(): Promise<GGenBackend> {
    if (this.#platform === "darwin-arm64") return "metal";
    let choice: Choice;
    try {
      choice = await this.#detect(false);
    } catch (error) {
      if (!this.#download || error instanceof HandlerFailure) throw error;
      choice = await this.#detect(true);
    }
    if (choice.missing) {
      await this.#merged();
      choice = await this.#detect(true);
    }
    return choice.backend;
  }

  /** The first backend of `AUTO_ORDER` with a binary whose devices are here; `remote` asks the release first. */
  async #detect(remote: boolean): Promise<Choice> {
    const installed = await this.#installed(AUTO_ORDER);
    const source = await this.#source(remote, installed);
    const candidates = this.#candidates(source, installed);
    const settled = source.consulted || !this.#download;
    if (settled && candidates.length === 1 && candidates[0] === "cpu") {
      return { backend: "cpu", missing: false };
    }
    const failures: ListerFailure[] = [];
    const listers = this.#listers(candidates, installed, source.manifest);
    const found = await firstDevices(listers, failures);
    if (found) {
      const available = new Set(found.devices.map((device) => device.backend));
      const backend = candidates.find((b) => available.has(b));
      if (backend) {
        const better = AUTO_ORDER.slice(0, AUTO_ORDER.indexOf(backend));
        const missing = !settled && better.some((b) => available.has(b));
        return { backend, missing };
      }
      const error = new Error(`none of ${candidates.join(", ")} has a device`);
      failures.push({ name: found.name, error });
    }
    throw new GGenError(
      "BINARY_UNAVAILABLE",
      `no ggen backend for ${this.#platform} runs here (${describe(failures)})`,
    );
  }

  async #source(remote: boolean, installed: readonly GGenBackend[]): Promise<Source> {
    if (!this.#download) return { consulted: false };
    const manifest = await this.#saved();
    if (!remote && (manifest || installed.length > 0)) return { manifest, consulted: false };
    try {
      return { manifest: await this.#merged(), consulted: true };
    } catch (unreachable) {
      return { consulted: true, unreachable };
    }
  }

  /** The backends that are installed or have an archive, in the order of `AUTO_ORDER`. */
  #candidates({ manifest, unreachable }: Source, installed: readonly GGenBackend[]): GGenBackend[] {
    const archives = manifest?.archives ?? {};
    const candidates = AUTO_ORDER.filter(
      (b) => installed.includes(b) || `${this.#platform}-${b}` in archives,
    );
    if (candidates.length > 0) return candidates;
    const where = this.#download ? `${this.#dir} or the manifest of ${SERVER_VERSION}` : this.#dir;
    const why = unreachable === undefined ? "" : ` (${message(unreachable)})`;
    throw new GGenError(
      "BINARY_UNAVAILABLE",
      `no ggen binary for ${this.#platform} in ${where}${why}`,
    );
  }

  /** The candidates' binaries, cpu's first, then the installed ones; `ggen-probe` stands in for those not installed. */
  #listers(
    candidates: readonly GGenBackend[],
    installed: readonly GGenBackend[],
    manifest: Manifest | undefined,
  ): Lister[] {
    const rank = (b: GGenBackend) => (b === "cpu" ? 0 : installed.includes(b) ? 1 : 2);
    const order = [...candidates].sort((a, b) => rank(a) - rank(b));
    const lister = (name: GGenBackend) => ({
      name,
      list: async () => devices(await this.#ensure(name)),
    });
    const probe = manifest?.probes?.[this.#platform];
    if (!probe) return order.map(lister);
    const listers: Lister[] = order.filter((b) => installed.includes(b)).map(lister);
    if (listers.length < order.length) listers.push(this.#probeLister(probe));
    return listers;
  }

  #resolvedLister(backend: GGenBackend, download: boolean): Lister {
    const options = { ...this.#options, backend, download };
    const list = async () => devices((await new Resolver(options).resolve()).path);
    return { name: backend, list };
  }

  #probeLister(probe: Manifest["archives"][string]): Lister {
    const list = async () => probeDevices(await ensureProbe(this.#dir, probe));
    return { name: "ggen-probe", list };
  }

  /** Those of `backends` whose executable is in `binaryDir`. */
  async #installed(backends: readonly GGenBackend[]): Promise<GGenBackend[]> {
    const present = await Promise.all(backends.map((b) => exists(executable(this.#dir, b))));
    return backends.filter((_, i) => present[i]);
  }

  #saved(): Promise<Manifest | undefined> {
    return savedManifest(this.#dir, SERVER_VERSION);
  }

  #fetched(): Promise<Manifest> {
    return releaseManifest(this.#dir, SERVER_VERSION, this.#options.releases ?? RELEASES);
  }

  /** The release's manifest with the entries of the saved one in their place. */
  #merged(): Promise<Manifest> {
    this.#release ??= (async () => {
      const release = await this.#fetched();
      const saved = await this.#saved();
      return {
        version: SERVER_VERSION,
        archives: { ...release.archives, ...saved?.archives },
        probes: { ...release.probes, ...saved?.probes },
      };
    })();
    this.#release.catch(() => (this.#release = undefined));
    return this.#release;
  }

  /** The executable of `backend`, checked when it is installed, else downloaded. */
  async #ensure(backend: GGenBackend): Promise<string> {
    const path = executable(this.#dir, backend);
    if (await exists(path)) {
      await this.#check(backend, path);
      return path;
    }
    if (!this.#download) {
      throw new GGenError("BINARY_UNAVAILABLE", `${path} not found and download is false`);
    }
    const saved = await this.#saved();
    const listed = saved && `${this.#platform}-${backend}` in saved.archives;
    await install(listed ? saved : await this.#merged(), this.#dir, backend, this.#options);
    if (this.#options.pruneBinaries !== false) await pruneVersions(this.#root, SERVER_VERSION);
    return path;
  }

  /** Refuses an installed binary of another version or from another archive than the saved manifest's. */
  async #check(backend: GGenBackend, path: string): Promise<void> {
    const key = `${this.#platform}-${backend}`;
    const expected = (await this.#saved())?.archives[key]?.sha256;
    const recorded = await readFile(join(this.#dir, key, ARCHIVE_DIGEST), "utf8").catch(
      () => undefined,
    );
    if (!expected || !recorded) return checkVersion(path, SERVER_VERSION);
    if (recorded.trim().toLowerCase() !== expected.toLowerCase()) {
      throw new GGenError(
        "BINARY_UNAVAILABLE",
        `${join(this.#dir, key)} holds another archive than the manifest of ${SERVER_VERSION}; remove it`,
      );
    }
  }
}
