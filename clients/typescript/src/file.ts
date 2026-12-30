import { randomUUID } from "node:crypto";
import { createReadStream, statSync } from "node:fs";
import { copyFile, mkdir, readFile, rename, rm, stat } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { Readable } from "node:stream";

/**
 * Where `save` moved each session file, and the file's identity there, so a resubmitted job's
 * outputs point to it.
 */
export type Moves = Map<string, { path: string; dev: number; ino: number }>;

export class GGenFile {
  readonly name: string;
  readonly mediaType: string;
  readonly size: number;
  readonly sha256: string;
  readonly #origin: string;
  readonly #moves: Moves;

  constructor(
    output: {
      name: string;
      mediaType: string;
      size: number;
      sha256: string;
      file: string;
    },
    moves: Moves = new Map(),
  ) {
    this.name = output.name;
    this.mediaType = output.mediaType;
    this.size = output.size;
    this.sha256 = output.sha256;
    this.#origin = output.file;
    this.#moves = moves;
  }

  /** Absolute path of the file. Removed after `outputTtl` or at `close` unless saved. */
  get file(): string {
    const moved = this.#moves.get(this.#origin);
    if (!moved) return this.#origin;
    const now = statSync(moved.path, { throwIfNoEntry: false });
    if (now && (now.dev !== moved.dev || now.ino !== moved.ino)) {
      throw new Error(`${moved.path} no longer holds ${this.name}; it was overwritten`);
    }
    return moved.path;
  }

  async bytes(): Promise<Uint8Array> {
    return new Uint8Array(await readFile(this.file));
  }

  stream(): ReadableStream<Uint8Array> {
    return Readable.toWeb(createReadStream(this.file)) as ReadableStream<Uint8Array>;
  }

  /** Moves the file to `path`; `file` is `path` afterwards, also in a resubmitted job's result. */
  async save(path: string): Promise<void> {
    const target = resolve(path);
    await mkdir(dirname(target), { recursive: true });
    const source = this.file;
    let identity = await stat(source);
    try {
      await rename(source, target);
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EXDEV") throw error;
      const copy = `${target}.${randomUUID()}.tmp`;
      try {
        await copyFile(source, copy);
        identity = await stat(copy);
        await rename(copy, target);
      } finally {
        await rm(copy, { force: true });
      }
      await rm(source, { force: true });
    }
    const { dev, ino } = identity;
    this.#moves.set(this.#origin, { path: target, dev, ino });
  }
}

/** A file of JSON that holds a `T`. */
export class GGenContentFile<T> extends GGenFile {
  async read(): Promise<T> {
    return JSON.parse(await readFile(this.file, "utf8")) as T;
  }
}
