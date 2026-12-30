import { randomUUID } from "node:crypto";
import { resolve } from "node:path";
import {
  type BinaryOptions,
  type GGenBackend,
  type GGenDevice,
  type GGenDownloadProgress,
  type GGenPlatform,
  listDevices,
  placeBinaries,
  platform,
  run,
  withBinary,
} from "./binary.ts";
import { GGenError, type GGenLogRecord } from "./errors.ts";
import { type GGenKinds, mediaInputs, outputClasses } from "./kinds.ts";
import type { Health } from "./client.ts";
import type { components } from "./openapi.ts";
import type { Moves } from "./file.ts";
import type { GGenOutput } from "./outputs.ts";
import { GGenServer } from "./server.ts";
import { Session } from "./session.ts";

type S = components["schemas"];
type MediaRef = S["MediaRef"];

export type GGenKind = keyof GGenKinds;
export type GGenRequest<K extends GGenKind> = GGenKinds[K]["request"];

/** Media are file paths, or `MediaRef` objects. */
export type GGenInputs<T> = T extends MediaRef
  ? Exclude<keyof T, "upload" | "path"> extends never
    ? string | T
    : { [K in keyof T]: GGenInputs<T[K]> }
  : T extends readonly (infer U)[]
    ? GGenInputs<U>[]
    : T extends object
      ? { [K in keyof T]: GGenInputs<T[K]> }
      : T;

type ReadonlyFrames<F> = F extends unknown
  ? { [P in keyof F]: F[P] extends number[] | undefined ? readonly number[] : F[P] }
  : never;

export type GGenFormats<K extends GGenKind> =
  GGenRequest<K> extends { formats?: infer F } ? ReadonlyFrames<F> : undefined;

type FormatOutputs<K extends GGenKind, Name extends string> =
  GGenKinds[K]["formatOutputs"] extends Record<Name, infer O> ? O : GGenKinds[K]["outputs"];

/** Optional `frames` give either shape. */
type VideoResult<K extends GGenKind, F> = F extends { frames: readonly number[] }
  ? FormatOutputs<K, "VideoFrames">
  : "frames" extends keyof F
    ? FormatOutputs<K, "VideoFrames"> | GGenKinds[K]["outputs"]
    : GGenKinds[K]["outputs"];

type FormatResult<K extends GGenKind, F> = F extends { images: string }
  ? FormatOutputs<K, "Frames">
  : F extends { image: string }
    ? FormatOutputs<K, "Frame">
    : F extends { audio: string }
      ? FormatOutputs<K, "Audio">
      : F extends { raster: string }
        ? FormatOutputs<K, "Raster">
        : VideoResult<K, F>;

type GGenOutputs<K extends GGenKind, F> = F extends unknown ? FormatResult<K, F> : never;

/** With `formats` that may take more than one shape, the union of their outputs. */
export type GGenResult<K extends GGenKind, F = undefined> = GGenOutputs<K, F> & {
  /** The request as run, with defaults and `seed` filled in. */
  request: GGenRequest<K>;
};

export interface GGenProgress {
  status: S["JobStatus"];
  queuePosition: number | null;
  /** Progress of `status` from 0 to 1, or null while unknown. */
  fraction: number | null;
}

export interface GGenJobOptions {
  onProgress?: ((progress: GGenProgress) => void) | undefined;
  /** Each line added to the job log. */
  onLog?: ((record: GGenLogRecord) => void) | undefined;
  signal?: AbortSignal | undefined;
  /** Job ID. Defaults to a random UUID. */
  id?: string | undefined;
}

export interface GGenRunOptions<K extends GGenKind, F> extends GGenJobOptions {
  inputs: GGenInputs<GGenRequest<K>["inputs"]>;
  components?: GGenRequest<K>["components"];
  formats?: F;
}

export interface GGenFetchOptions<K extends GGenKind> extends GGenJobOptions {
  components?: GGenRequest<K>["components"];
  /** Computes the SHA-256 of each weight already in `modelDir` instead of trusting its record. */
  verify?: boolean | undefined;
}

/** A kind with the components that replace its defaults. */
export type GGenModel = {
  [K in GGenKind]: { kind: K; components?: GGenRequest<K>["components"] };
}[GGenKind];

interface GGenBaseOptions {
  /** The binaries go to `<binaryDir>/<version>`. Defaults to `~/.cache/ggen/bin`. */
  binaryDir?: string | undefined;
  /** `false` keeps the other versions' directories in `binaryDir` after downloading a binary. */
  pruneBinaries?: boolean | undefined;
  /** `false` downloads neither the binary nor weights. With `url`, only the binary. */
  download?: boolean | undefined;
  onDownload?: ((progress: GGenDownloadProgress) => void) | undefined;
  /** `--output-ttl`: the seconds a finished job and its unsaved outputs last. Defaults to 3600. */
  outputTtl?: number | undefined;
}

/** Runs jobs in a `ggen session` of this machine. */
export interface GGenLocalOptions extends GGenBaseOptions {
  /** `--model-dir`. Defaults to the binary's default, `~/.cache/ggen/models`. */
  modelDir?: string | readonly string[] | undefined;
  /** `auto`, the default, runs the first of cuda, rocm, vulkan and cpu that `GGen.devices()` lists; Metal on macOS arm64. */
  backend?: GGenBackend | "auto" | undefined;
  /** `--device`: the `index` of a device of the backend, as `GGen.devices()` gives it. Defaults to 0. */
  device?: number | undefined;
  /** Passed to the process as `HF_TOKEN`. */
  hfToken?: string | undefined;
  /** Passed to the process as `CIVITAI_TOKEN`. */
  civitaiToken?: string | undefined;
  /** `fake` runs jobs without an engine or weights, as `--engine fake`. */
  engine?: "native" | "fake" | undefined;
  url?: undefined;
  apiKey?: undefined;
  runpod?: undefined;
  onProvision?: undefined;
}

/** Relays jobs to a `ggen serve` through the CPU binary, Metal on macOS arm64. */
export interface GGenRelayOptions extends GGenBaseOptions {
  /** The URL of the `ggen serve`. */
  url: string;
  apiKey?: string | undefined;
  modelDir?: undefined;
  backend?: undefined;
  device?: undefined;
  hfToken?: undefined;
  civitaiToken?: undefined;
  engine?: undefined;
  runpod?: undefined;
  onProvision?: undefined;
}

export interface GGenRunpodOptions {
  /** The GPU IDs, such as `NVIDIA A40`, tried in order until one can be placed. */
  gpu: string | readonly string[];
  /** `--runpod-name`: the Pod is `ggen-<name>`, and a session of the same name reuses it. Defaults to a random name. */
  name?: string | undefined;
  /** `--runpod-container-disk`: the GB of the Pod's container disk, which holds the weights. Defaults to 100. */
  containerDisk?: number | undefined;
  /**
   * `--runpod-unused-timeout`: the seconds the Pod stays once no session or job uses it, at least 60. Defaults to 300.
   * A reused Pod keeps the value it was created with.
   */
  unusedTimeout?: number | undefined;
  /** Defaults to the `RUNPOD_API_KEY` environment variable. */
  apiKey?: string | undefined;
}

export type GGenProvision = Omit<S["SessionProvision"], "type">;

/** Relays jobs to a `ggen serve` on a Runpod Pod it starts, through the CPU binary, Metal on macOS arm64. */
export interface GGenRunpodRelayOptions extends GGenBaseOptions {
  runpod: GGenRunpodOptions;
  /** Until the Pod's server answers. */
  onProvision?: ((progress: GGenProvision) => void) | undefined;
  /** Passed to the Pod as `HF_TOKEN`. */
  hfToken?: string | undefined;
  /** Passed to the Pod as `CIVITAI_TOKEN`. */
  civitaiToken?: string | undefined;
  /** The `GGEN_API_KEY` of the Pod's server. Defaults to a new Pod's random key, or a reused Pod's own. */
  apiKey?: string | undefined;
  url?: undefined;
  modelDir?: undefined;
  backend?: undefined;
  device?: undefined;
  engine?: undefined;
}

export type GGenOptions = GGenLocalOptions | GGenRelayOptions | GGenRunpodRelayOptions;

/** An instance a session started on a GPU cloud, as `ggen instances list` gives it. */
export interface GGenInstance {
  provider: "runpod";
  /** The provider's ID of the instance. */
  id: string;
  /** The session's name, such as `runpod.name`. */
  name: string;
  gpu: string;
  status: string;
  createdAt: string;
  /** The URL of its server, for `GGen.open({ url })`. */
  url: string;
  /** Queued and running jobs, or null when its server does not answer. */
  jobs: number | null;
}

export interface GGenInstancesOptions extends Pick<
  GGenBaseOptions,
  "binaryDir" | "pruneBinaries" | "download" | "onDownload"
> {
  runpod?: Pick<GGenRunpodOptions, "apiKey"> | undefined;
}

export interface GGenStopInstancesOptions extends GGenInstancesOptions {
  /** The names to stop. Defaults to every instance. */
  names?: readonly string[] | undefined;
  /** Stops instances with queued or running jobs too. */
  force?: boolean | undefined;
}

/** Runs a `ggen serve` of this machine. */
export interface GGenServeOptions extends Omit<GGenLocalOptions, "url" | "apiKey" | "outputTtl"> {
  /** `--host`: an IP address. Defaults to `127.0.0.1`. */
  host?: string | undefined;
  /** `--port`. Defaults to 0, a free port. */
  port?: number | undefined;
  /** The bearer token every request must carry. */
  apiKey?: string | undefined;
}

export type GGenDevicesOptions = Pick<
  GGenOptions,
  "binaryDir" | "pruneBinaries" | "download" | "onDownload"
>;

/** What to ship with an app: the binaries of a platform and the weights of models. */
export interface GGenBundleOptions {
  /** The models whose weights go to `modelDir`. */
  models?: readonly (GGenKind | GGenModel)[] | undefined;
  /** The platform of the binaries. Defaults to this machine's. */
  platform?: GGenPlatform | undefined;
  /** The backends whose binaries go to `<binaryDir>/<version>`, given with it. */
  backends?: readonly GGenBackend[] | undefined;
  binaryDir?: string | undefined;
  /** Defaults to the binary's default, `~/.cache/ggen/models`. */
  modelDir?: string | readonly string[] | undefined;
  /** Passed to the process as `HF_TOKEN`. */
  hfToken?: string | undefined;
  /** Passed to the process as `CIVITAI_TOKEN`. */
  civitaiToken?: string | undefined;
  /** Computes the SHA-256 of each weight already in `modelDir` instead of trusting its record. */
  verify?: boolean | undefined;
  onProgress?: ((kind: GGenKind, progress: GGenProgress) => void) | undefined;
  signal?: AbortSignal | undefined;
}

export class GGen implements AsyncDisposable {
  readonly #session: Session;
  readonly #moves: Moves = new Map();
  readonly backend: GGenBackend;

  private constructor(session: Session) {
    this.#session = session;
    this.backend = session.backend;
  }

  static async open(options: GGenOptions = {}): Promise<GGen> {
    const mode =
      options.runpod !== undefined ? "runpod" : options.url !== undefined ? "url" : "local";
    const keys = {
      local: ["apiKey", "onProvision"] as const,
      url: [
        "modelDir",
        "backend",
        "device",
        "hfToken",
        "civitaiToken",
        "engine",
        "onProvision",
      ] as const,
      runpod: ["url", "modelDir", "backend", "device", "engine"] as const,
    }[mode];
    const misplaced = keys.filter((key) => options[key] !== undefined);
    if (misplaced.length > 0) {
      const where = { local: "with url or runpod", url: "without url", runpod: "without runpod" }[
        mode
      ];
      throw new GGenError("INPUT_INVALID", `${misplaced.join(", ")}: only ${where}`, {
        field: misplaced[0],
      });
    }
    checkApiKey(options.apiKey);
    if (options.runpod !== undefined) checkRunpod(options.runpod);
    const binary = {
      binaryDir: options.binaryDir,
      pruneBinaries: options.pruneBinaries,
      backend: mode === "local" ? options.backend : relayBackend(),
      download: options.download,
      onDownload: options.onDownload,
    };
    return withBinary(binary, ({ path, backend }) => GGen.#start(path, backend, options));
  }

  /** Starts a `ggen serve` that keeps the caller's process alive until it exits. */
  static async serve(options: GGenServeOptions = {}): Promise<GGenServer> {
    if ((options as GGenOptions).url !== undefined) {
      throw new GGenError("INPUT_INVALID", "url: only with GGen.open", { field: "url" });
    }
    checkApiKey(options.apiKey);
    const binary = {
      binaryDir: options.binaryDir,
      pruneBinaries: options.pruneBinaries,
      backend: options.backend,
      download: options.download,
      onDownload: options.onDownload,
    };
    return withBinary(binary, ({ path, backend }) => {
      const env = childEnv();
      const args = localArgs(options, backend, env);
      if (options.host !== undefined) args.push("--host", options.host);
      if (options.port !== undefined) args.push("--port", String(options.port));
      if (options.apiKey !== undefined) {
        env.GGEN_API_KEY = options.apiKey;
      }
      return GGenServer.start(path, backend, args, env);
    });
  }

  /** The instances that sessions started on GPU clouds, as `ggen instances list`. */
  static instances(options: GGenInstancesOptions = {}): Promise<GGenInstance[]> {
    return instancesCommand(["list"], options);
  }

  /**
   * Stops the instances no session or job uses, or every one with `force`,
   * as `ggen instances stop`, and returns those it stopped.
   */
  static stopInstances(options: GGenStopInstancesOptions = {}): Promise<GGenInstance[]> {
    for (const name of options.names ?? []) checkName(name, "names");
    const args = options.force ? ["stop", "--force"] : ["stop"];
    return instancesCommand([...args, "--", ...(options.names ?? [])], options);
  }

  /** The devices of the backends this machine can run, as `ggen devices`. */
  static devices(options: GGenDevicesOptions = {}): Promise<GGenDevice[]> {
    return listDevices(options);
  }

  /**
   * Writes the binaries of `backends` for `platform` to `binaryDir` and the weights of
   * `models` to `modelDir`, with the CPU binary of this machine, Metal on macOS arm64.
   */
  static bundle(options: GGenBundleOptions): Promise<void> {
    return bundle(options, { backend: relayBackend() });
  }

  static async #start(binary: string, backend: GGenBackend, options: GGenOptions): Promise<GGen> {
    const env = childEnv();
    let args: string[];
    if (options.runpod !== undefined) {
      return GGen.#startRunpod(binary, options, env);
    } else if (options.url !== undefined) {
      args = ["--url", options.url];
      if (options.apiKey !== undefined) {
        env.GGEN_API_KEY = options.apiKey;
      }
    } else {
      args = localArgs(options, backend, env);
    }
    args.push(...outputArgs(options));
    return new GGen(await Session.start(binary, args, env));
  }

  static async #startRunpod(
    binary: string,
    options: GGenRunpodRelayOptions,
    env: NodeJS.ProcessEnv,
  ): Promise<GGen> {
    const { runpod } = options;
    const name = runpod.name ?? randomUUID().replaceAll("-", "").slice(0, 16);
    const args = [`--runpod-name=${name}`, ...outputArgs(options)];
    for (const gpu of [runpod.gpu].flat()) args.push(`--runpod-gpu=${gpu}`);
    if (runpod.containerDisk !== undefined) {
      args.push(`--runpod-container-disk=${runpod.containerDisk}`);
    }
    if (runpod.unusedTimeout !== undefined) {
      args.push(`--runpod-unused-timeout=${runpod.unusedTimeout}`);
    }
    if (runpod.apiKey !== undefined) env.RUNPOD_API_KEY = runpod.apiKey;
    if (options.apiKey !== undefined) env.GGEN_API_KEY = options.apiKey;
    if (options.hfToken !== undefined) env.HF_TOKEN = options.hfToken;
    if (options.civitaiToken !== undefined) env.CIVITAI_TOKEN = options.civitaiToken;
    const onProvision = options.onProvision;
    const session = await Session.start(
      binary,
      args,
      env,
      onProvision && (({ name, status, elapsedMs }) => onProvision({ name, status, elapsedMs })),
    );
    return new GGen(session);
  }

  async run<K extends GGenKind, const F extends GGenFormats<K> | undefined = undefined>(
    kind: K,
    options: GGenRunOptions<K, F>,
  ): Promise<GGenResult<K, F>> {
    const request: Record<string, unknown> = {
      kind,
      inputs: toMediaRefs(kind, options.inputs as Record<string, unknown>),
    };
    if (options.components !== undefined) request.components = options.components;
    if (options.formats !== undefined) request.formats = options.formats;
    const done = await this.#run(request, options);
    const result: Record<string, GGenOutput | unknown> = { request: done.request };
    try {
      for (const output of done.outputs) result[output.name] = toOutput(output, this.#moves);
    } catch (cause) {
      throw new GGenError("INTERNAL", `an unreadable event: ${String(cause)}`, { cause });
    }
    return result as GGenResult<K, F>;
  }

  /** Downloads the weights `kind` loads, the defaults with `components` in their place, without running the model. */
  async fetch<K extends GGenKind>(kind: K, options: GGenFetchOptions<K> = {}): Promise<void> {
    const model: Record<string, unknown> = { kind };
    if (options.components !== undefined) model.components = options.components;
    const request: Record<string, unknown> = { kind: "fetch", model };
    if (options.verify) request.verify = true;
    await this.#run(request, options);
  }

  /** The backend, the device that runs jobs, the devices with their free memory, and the loaded model. */
  health(): Promise<Health> {
    return this.#session.health();
  }

  /** The process ID of `ggen session`. */
  get pid(): number | undefined {
    return this.#session.pid;
  }

  /** Cancels unfinished jobs, removes unsaved outputs and ends the process. */
  async close(): Promise<void> {
    await this.#session.close();
  }

  [Symbol.asyncDispose](): Promise<void> {
    return this.close();
  }

  async #run(request: Record<string, unknown>, options: GGenJobOptions) {
    const { signal, onProgress, onLog } = options;
    signal?.throwIfAborted();
    const id = options.id === undefined || options.id === "" ? randomUUID() : options.id;
    const job = this.#session.submit(id, request, {
      onStatus: ({ status, queuePosition, fraction }) =>
        onProgress?.({ status, queuePosition, fraction }),
      onLog: (message) => onLog?.(message.record),
    });
    if (!signal) return job.done;
    let abort!: () => void;
    const aborted = new Promise<never>((_, reject) => {
      abort = () => {
        job.cancel();
        reject(signal.reason);
      };
      signal.addEventListener("abort", abort, { once: true });
    });
    job.done.catch(() => {});
    try {
      return await Promise.race([job.done, aborted]);
    } finally {
      signal.removeEventListener("abort", abort);
    }
  }
}

export async function bundle(
  options: GGenBundleOptions,
  runner: BinaryOptions & Pick<GGenLocalOptions, "engine">,
): Promise<void> {
  const backends = options.backends ?? [];
  if ((options.binaryDir === undefined) !== (backends.length === 0)) {
    const field = options.binaryDir === undefined ? "binaryDir" : "backends";
    throw new GGenError("INPUT_INVALID", "binaryDir, backends: only together", { field });
  }
  const { signal } = options;
  signal?.throwIfAborted();
  if (options.binaryDir !== undefined) {
    const target = {
      platform: options.platform ?? platform(),
      backends,
      binaryDir: options.binaryDir,
    };
    await placeBinaries(runner, target, signal);
  }
  const models = (options.models ?? []).map((model): GGenModel =>
    typeof model === "string" ? ({ kind: model } as GGenModel) : model,
  );
  if (models.length === 0) return;
  const ggen = await GGen.open({
    binaryDir: runner.binaryDir,
    backend: runner.backend,
    engine: runner.engine,
    modelDir: options.modelDir,
    hfToken: options.hfToken,
    civitaiToken: options.civitaiToken,
  });
  try {
    for (const { kind, components } of models) {
      await ggen.fetch(kind, {
        components,
        verify: options.verify,
        signal,
        onProgress: (progress) => options.onProgress?.(kind, progress),
      });
    }
  } finally {
    await ggen.close();
  }
}

/** A relay runs no engine; the binary is the platform's lightest. */
function childEnv(): NodeJS.ProcessEnv {
  return Object.fromEntries(
    Object.entries(process.env).filter(([name]) => name.toUpperCase() !== "GGEN_API_KEY"),
  );
}

function localArgs(
  options: GGenLocalOptions | GGenServeOptions,
  backend: GGenBackend,
  env: NodeJS.ProcessEnv,
): string[] {
  const args: string[] = [];
  const dirs = options.modelDir === undefined ? [] : [options.modelDir].flat();
  for (const dir of dirs) args.push("--model-dir", dir);
  args.push("--backend", backend);
  if (options.device !== undefined) args.push("--device", String(options.device));
  if (options.engine !== undefined) args.push("--engine", options.engine);
  if (options.download === false) args.push("--offline");
  if (options.hfToken !== undefined) env.HF_TOKEN = options.hfToken;
  if (options.civitaiToken !== undefined) env.CIVITAI_TOKEN = options.civitaiToken;
  return args;
}

function checkApiKey(apiKey: string | undefined): void {
  if (apiKey === "") throw new GGenError("INPUT_INVALID", "apiKey: empty", { field: "apiKey" });
}

function checkName(name: unknown, field: string): void {
  if (typeof name !== "string" || !/^[a-z0-9-]{1,32}$/.test(name)) {
    throw new GGenError("INPUT_INVALID", `${field}: expected 1 to 32 of a-z, 0-9 and -`, {
      field,
    });
  }
}

function checkRunpod(runpod: GGenRunpodOptions): void {
  const gpus = [runpod.gpu].flat();
  if (gpus.length === 0 || gpus.some((gpu) => typeof gpu !== "string" || gpu === "")) {
    throw new GGenError("INPUT_INVALID", "runpod.gpu: expected GPU IDs", { field: "runpod.gpu" });
  }
  if (runpod.name !== undefined) checkName(runpod.name, "runpod.name");
  for (const [field, least] of [
    ["containerDisk", 1],
    ["unusedTimeout", 60],
  ] as const) {
    const value = runpod[field];
    if (value !== undefined && !(Number.isInteger(value) && value >= least)) {
      throw new GGenError(
        "INPUT_INVALID",
        `runpod.${field}: expected an integer of at least ${least}`,
        {
          field: `runpod.${field}`,
        },
      );
    }
  }
}

function instancesCommand(args: string[], options: GGenInstancesOptions): Promise<GGenInstance[]> {
  const binary = {
    binaryDir: options.binaryDir,
    pruneBinaries: options.pruneBinaries,
    backend: relayBackend(),
    download: options.download,
    onDownload: options.onDownload,
  };
  return withBinary(binary, async ({ path }) => {
    const env = childEnv();
    if (options.runpod?.apiKey !== undefined) env.RUNPOD_API_KEY = options.runpod.apiKey;
    const text = await run(path, ["instances", ...args], { env });
    let instances: unknown;
    try {
      instances = JSON.parse(text);
    } catch {}
    if (!Array.isArray(instances)) {
      throw new GGenError("PROCESS_EXITED", `${path} instances printed no instances`);
    }
    return instances as GGenInstance[];
  });
}

function relayBackend(): GGenBackend {
  return platform() === "darwin-arm64" ? "metal" : "cpu";
}

function outputArgs({ outputTtl }: GGenOptions): string[] {
  return outputTtl === undefined ? [] : [`--output-ttl=${outputTtl}`];
}

function toOutput(output: S["SessionOutput"], moves: Moves): GGenOutput {
  return new outputClasses[output.type](output as never, moves);
}

function toMediaRefs(kind: string, inputs: Record<string, unknown>): Record<string, unknown> {
  const converted = { ...inputs };
  for (const key of Object.hasOwn(mediaInputs, kind) ? mediaInputs[kind]! : []) {
    if (key in converted) converted[key] = toMediaRef(converted[key]);
  }
  return converted;
}

function toMediaRef(value: unknown): unknown {
  if (typeof value === "string") return { path: value && resolve(value) };
  if (Array.isArray(value)) return value.map(toMediaRef);
  if (value !== null && typeof value === "object") {
    const ref = { ...(value as Record<string, unknown>) };
    if (typeof ref.path === "string" && ref.path !== "") ref.path = resolve(ref.path);
    if ("frames" in ref) ref.frames = toMediaRef(ref.frames);
    if (ref.audio !== undefined && ref.audio !== null) ref.audio = toMediaRef(ref.audio);
    return ref;
  }
  return value;
}
