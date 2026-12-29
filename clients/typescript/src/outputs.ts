import { randomUUID } from "node:crypto";
import { createReadStream, statSync } from "node:fs";
import { copyFile, mkdir, readFile, rename, rm, stat } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { Readable } from "node:stream";
import type { components } from "./openapi.ts";

type S = components["schemas"];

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

export class GGenImage extends GGenFile {
  readonly width: number;
  readonly height: number;

  constructor(output: S["SessionImageOutput"], moves?: Moves) {
    super(output, moves);
    this.width = output.width;
    this.height = output.height;
  }
}

export class GGenAudio extends GGenFile {
  readonly sampleRate: number;
  readonly channels: number;

  constructor(output: S["SessionAudioOutput"], moves?: Moves) {
    super(output, moves);
    this.sampleRate = output.sampleRate;
    this.channels = output.channels;
  }
}

export class GGenVideo extends GGenFile {
  readonly width: number;
  readonly height: number;
  readonly fps: number;
  /** Number of frames. */
  readonly count: number;
  readonly audio: { sampleRate: number; channels: number } | undefined;

  constructor(output: S["SessionVideoOutput"], moves?: Moves) {
    super(output, moves);
    this.width = output.width;
    this.height = output.height;
    this.fps = output.fps;
    this.count = output.count;
    this.audio = output.audio;
  }
}

export type GGenTranscriptContent = S["Transcript"];

export class GGenTranscript extends GGenFile {
  constructor(output: S["SessionTranscriptOutput"], moves?: Moves) {
    super(output, moves);
  }

  async read(): Promise<GGenTranscriptContent> {
    return JSON.parse(await readFile(this.file, "utf8")) as GGenTranscriptContent;
  }
}

export type GGenBeatsContent = S["Beats"];

export class GGenBeats extends GGenFile {
  constructor(output: S["SessionBeatsOutput"], moves?: Moves) {
    super(output, moves);
  }

  async read(): Promise<GGenBeatsContent> {
    return JSON.parse(await readFile(this.file, "utf8")) as GGenBeatsContent;
  }
}

/** Float32 values without a header, `channels` per pixel, row by row from the top left; for video, frame after frame. */
export class GGenRaster extends GGenFile {
  readonly width: number;
  readonly height: number;
  readonly channels: number;
  readonly dtype: "float32";
  readonly byteOrder: "little";
  readonly layout: "hwc";
  /** The number of frames, for video. */
  readonly count: number | undefined;
  /** For video. */
  readonly fps: number | undefined;

  constructor(output: S["SessionRasterOutput"], moves?: Moves) {
    super(output, moves);
    this.width = output.width;
    this.height = output.height;
    this.channels = output.channels;
    this.dtype = output.dtype;
    this.byteOrder = output.byteOrder;
    this.layout = output.layout;
    this.count = output.count;
    this.fps = output.fps;
  }
}

export type GGenIntrinsicsContent = S["Intrinsics"];

export class GGenIntrinsics extends GGenFile {
  constructor(output: S["SessionIntrinsicsOutput"], moves?: Moves) {
    super(output, moves);
  }

  async read(): Promise<GGenIntrinsicsContent> {
    return JSON.parse(await readFile(this.file, "utf8")) as GGenIntrinsicsContent;
  }
}

export type GGenEmbeddingContent = S["Embedding"];

export class GGenEmbedding extends GGenFile {
  constructor(output: S["SessionEmbeddingOutput"], moves?: Moves) {
    super(output, moves);
  }

  async read(): Promise<GGenEmbeddingContent> {
    return JSON.parse(await readFile(this.file, "utf8")) as GGenEmbeddingContent;
  }
}

export type GGenDetection = S["Detection"];

export type GGenDetectionsContent = S["Detections"];

export class GGenDetections extends GGenFile {
  constructor(output: S["SessionDetectionsOutput"], moves?: Moves) {
    super(output, moves);
  }

  async read(): Promise<GGenDetectionsContent> {
    return JSON.parse(await readFile(this.file, "utf8")) as GGenDetectionsContent;
  }
}

export type GGenShot = S["Shot"];

export type GGenShotsContent = S["Shots"];

export class GGenShots extends GGenFile {
  constructor(output: S["SessionShotsOutput"], moves?: Moves) {
    super(output, moves);
  }

  async read(): Promise<GGenShotsContent> {
    return JSON.parse(await readFile(this.file, "utf8")) as GGenShotsContent;
  }
}

export type GGenTrackedBox = S["TrackedBox"];

export type GGenObjectTrack = S["ObjectTrack"];

export type GGenTracksContent = S["Tracks"];

export class GGenTracks extends GGenFile {
  constructor(output: S["SessionTracksOutput"], moves?: Moves) {
    super(output, moves);
  }

  async read(): Promise<GGenTracksContent> {
    return JSON.parse(await readFile(this.file, "utf8")) as GGenTracksContent;
  }
}

export type GGenKeypoint = S["Keypoint"];

export type GGenPose = S["Pose"];

export type GGenPosesContent = S["Poses"];

export class GGenPoses extends GGenFile {
  constructor(output: S["SessionPosesOutput"], moves?: Moves) {
    super(output, moves);
  }

  async read(): Promise<GGenPosesContent> {
    return JSON.parse(await readFile(this.file, "utf8")) as GGenPosesContent;
  }
}

export type GGenLandmark = S["Landmark"];

export type GGenFace = S["Face"];

export type GGenFacesContent = S["Faces"];

export class GGenFaces extends GGenFile {
  constructor(output: S["SessionFacesOutput"], moves?: Moves) {
    super(output, moves);
  }

  async read(): Promise<GGenFacesContent> {
    return JSON.parse(await readFile(this.file, "utf8")) as GGenFacesContent;
  }
}

export type GGenCaptionContent = S["Caption"];

export class GGenCaption extends GGenFile {
  constructor(output: S["SessionCaptionOutput"], moves?: Moves) {
    super(output, moves);
  }

  async read(): Promise<GGenCaptionContent> {
    return JSON.parse(await readFile(this.file, "utf8")) as GGenCaptionContent;
  }
}

export type GGenClassScore = S["ClassScore"];

export type GGenClassesContent = S["Classes"];

export class GGenClasses extends GGenFile {
  constructor(output: S["SessionClassesOutput"], moves?: Moves) {
    super(output, moves);
  }

  async read(): Promise<GGenClassesContent> {
    return JSON.parse(await readFile(this.file, "utf8")) as GGenClassesContent;
  }
}

export type GGenTrackedPoint = S["TrackedPoint"];

export type GGenTrajectory = S["Trajectory"];

export type GGenTrajectoriesContent = S["Trajectories"];

export class GGenTrajectories extends GGenFile {
  constructor(output: S["SessionTrajectoriesOutput"], moves?: Moves) {
    super(output, moves);
  }

  async read(): Promise<GGenTrajectoriesContent> {
    return JSON.parse(await readFile(this.file, "utf8")) as GGenTrajectoriesContent;
  }
}

export type GGenCamera = S["Camera"];

export type GGenCamerasContent = S["Cameras"];

export class GGenCameras extends GGenFile {
  constructor(output: S["SessionCamerasOutput"], moves?: Moves) {
    super(output, moves);
  }

  async read(): Promise<GGenCamerasContent> {
    return JSON.parse(await readFile(this.file, "utf8")) as GGenCamerasContent;
  }
}

export class GGenImages {
  readonly name: string;
  readonly mediaType: string;
  readonly count: number;
  readonly width: number;
  readonly height: number;
  readonly fps: number | undefined;
  readonly items: GGenImage[];

  constructor(output: S["SessionImagesOutput"], moves?: Moves) {
    this.name = output.name;
    this.mediaType = output.mediaType;
    this.count = output.count;
    this.width = output.width;
    this.height = output.height;
    this.fps = output.fps;
    this.items = output.items.map(
      (item, index) =>
        new GGenImage(
          {
            ...item,
            name: `${output.name}/${index}`,
            type: "image",
            mediaType: output.mediaType,
            width: output.width,
            height: output.height,
          },
          moves,
        ),
    );
  }
}

export type GGenOutput =
  | GGenImage
  | GGenImages
  | GGenAudio
  | GGenVideo
  | GGenTranscript
  | GGenBeats
  | GGenRaster
  | GGenIntrinsics
  | GGenEmbedding
  | GGenDetections
  | GGenShots
  | GGenTracks
  | GGenPoses
  | GGenFaces
  | GGenCaption
  | GGenClasses
  | GGenTrajectories
  | GGenCameras;

export function toOutput(output: S["SessionOutput"], moves?: Moves): GGenOutput {
  switch (output.type) {
    case "image":
      return new GGenImage(output, moves);
    case "images":
      return new GGenImages(output, moves);
    case "audio":
      return new GGenAudio(output, moves);
    case "video":
      return new GGenVideo(output, moves);
    case "transcript":
      return new GGenTranscript(output, moves);
    case "beats":
      return new GGenBeats(output, moves);
    case "raster":
      return new GGenRaster(output, moves);
    case "intrinsics":
      return new GGenIntrinsics(output, moves);
    case "embedding":
      return new GGenEmbedding(output, moves);
    case "detections":
      return new GGenDetections(output, moves);
    case "shots":
      return new GGenShots(output, moves);
    case "tracks":
      return new GGenTracks(output, moves);
    case "poses":
      return new GGenPoses(output, moves);
    case "faces":
      return new GGenFaces(output, moves);
    case "caption":
      return new GGenCaption(output, moves);
    case "classes":
      return new GGenClasses(output, moves);
    case "trajectories":
      return new GGenTrajectories(output, moves);
    case "cameras":
      return new GGenCameras(output, moves);
  }
}
