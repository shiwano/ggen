// Generated from openapi.json by scripts/generate.ts.
import { GGenContentFile, GGenFile, type Moves } from "./file.ts";
import type { components } from "./openapi.ts";

type S = components["schemas"];

export class GGenAudio extends GGenFile {
  readonly channels: number;
  readonly sampleRate: number;

  constructor(output: S["SessionAudioOutput"], moves?: Moves) {
    super(output, moves);
    this.channels = output.channels;
    this.sampleRate = output.sampleRate;
  }
}

export type GGenBeatsContent = S["Beats"];

export class GGenBeats extends GGenContentFile<GGenBeatsContent> {
  constructor(output: S["SessionBeatsOutput"], moves?: Moves) {
    super(output, moves);
  }
}

export type GGenCamera = S["Camera"];

export type GGenCamerasContent = S["Cameras"];

export class GGenCameras extends GGenContentFile<GGenCamerasContent> {
  constructor(output: S["SessionCamerasOutput"], moves?: Moves) {
    super(output, moves);
  }
}

export type GGenCaptionContent = S["Caption"];

export class GGenCaption extends GGenContentFile<GGenCaptionContent> {
  constructor(output: S["SessionCaptionOutput"], moves?: Moves) {
    super(output, moves);
  }
}

export type GGenClassScore = S["ClassScore"];

export type GGenClassesContent = S["Classes"];

export class GGenClasses extends GGenContentFile<GGenClassesContent> {
  constructor(output: S["SessionClassesOutput"], moves?: Moves) {
    super(output, moves);
  }
}

export type GGenBox = S["Box"];

export type GGenDetection = S["Detection"];

export type GGenDetectionsContent = S["Detections"];

export class GGenDetections extends GGenContentFile<GGenDetectionsContent> {
  constructor(output: S["SessionDetectionsOutput"], moves?: Moves) {
    super(output, moves);
  }
}

export type GGenEmbeddingContent = S["Embedding"];

export class GGenEmbedding extends GGenContentFile<GGenEmbeddingContent> {
  constructor(output: S["SessionEmbeddingOutput"], moves?: Moves) {
    super(output, moves);
  }
}

export type GGenLandmark = S["Landmark"];

export type GGenFace = S["Face"];

export type GGenFacesContent = S["Faces"];

export class GGenFaces extends GGenContentFile<GGenFacesContent> {
  constructor(output: S["SessionFacesOutput"], moves?: Moves) {
    super(output, moves);
  }
}

export class GGenImage extends GGenFile {
  readonly height: number;
  readonly width: number;

  constructor(output: S["SessionImageOutput"], moves?: Moves) {
    super(output, moves);
    this.height = output.height;
    this.width = output.width;
  }
}

export class GGenImages {
  readonly count: number;
  /** Present for all frames of a video. */
  readonly fps: number | undefined;
  /** Shared by all items. */
  readonly height: number;
  readonly items: GGenImage[];
  readonly mediaType: "image/png";
  readonly name: string;
  /** Shared by all items. */
  readonly width: number;

  constructor(output: S["SessionImagesOutput"], moves?: Moves) {
    this.count = output.count;
    this.fps = output.fps;
    this.height = output.height;
    this.items = imagesOf(output).map((item) => new GGenImage(item, moves));
    this.mediaType = output.mediaType;
    this.name = output.name;
    this.width = output.width;
  }
}

export type GGenIntrinsicsContent = S["Intrinsics"];

export class GGenIntrinsics extends GGenContentFile<GGenIntrinsicsContent> {
  constructor(output: S["SessionIntrinsicsOutput"], moves?: Moves) {
    super(output, moves);
  }
}

export type GGenKeypoint = S["Keypoint"];

export type GGenPose = S["Pose"];

export type GGenPosesContent = S["Poses"];

export class GGenPoses extends GGenContentFile<GGenPosesContent> {
  constructor(output: S["SessionPosesOutput"], moves?: Moves) {
    super(output, moves);
  }
}

/** Float32 values without a header, `channels` per pixel, row by row from the top left; for video, frame after frame. */
export class GGenRaster extends GGenFile {
  readonly byteOrder: "little";
  readonly channels: number;
  /** The number of frames. Present for video. */
  readonly count: number | undefined;
  readonly dtype: "float32";
  /** Present for video. */
  readonly fps: number | undefined;
  readonly height: number;
  readonly layout: "hwc";
  readonly width: number;

  constructor(output: S["SessionRasterOutput"], moves?: Moves) {
    super(output, moves);
    this.byteOrder = output.byteOrder;
    this.channels = output.channels;
    this.count = output.count;
    this.dtype = output.dtype;
    this.fps = output.fps;
    this.height = output.height;
    this.layout = output.layout;
    this.width = output.width;
  }
}

export type GGenShot = S["Shot"];

export type GGenShotsContent = S["Shots"];

export class GGenShots extends GGenContentFile<GGenShotsContent> {
  constructor(output: S["SessionShotsOutput"], moves?: Moves) {
    super(output, moves);
  }
}

export type GGenTrackedBox = S["TrackedBox"];

export type GGenObjectTrack = S["ObjectTrack"];

export type GGenTracksContent = S["Tracks"];

export class GGenTracks extends GGenContentFile<GGenTracksContent> {
  constructor(output: S["SessionTracksOutput"], moves?: Moves) {
    super(output, moves);
  }
}

export type GGenTrackedPoint = S["TrackedPoint"];

export type GGenTrajectory = S["Trajectory"];

export type GGenTrajectoriesContent = S["Trajectories"];

export class GGenTrajectories extends GGenContentFile<GGenTrajectoriesContent> {
  constructor(output: S["SessionTrajectoriesOutput"], moves?: Moves) {
    super(output, moves);
  }
}

export type GGenTranscriptSpan = S["TranscriptSpan"];

export type GGenTranscriptContent = S["Transcript"];

export class GGenTranscript extends GGenContentFile<GGenTranscriptContent> {
  constructor(output: S["SessionTranscriptOutput"], moves?: Moves) {
    super(output, moves);
  }
}

export class GGenVideo extends GGenFile {
  readonly audio: { channels: number; sampleRate: number } | undefined;
  /** Number of frames. */
  readonly count: number;
  readonly fps: number;
  readonly height: number;
  readonly width: number;

  constructor(output: S["SessionVideoOutput"], moves?: Moves) {
    super(output, moves);
    this.audio = output.audio;
    this.count = output.count;
    this.fps = output.fps;
    this.height = output.height;
    this.width = output.width;
  }
}

/** The items of `output`, each as an output of its own. */
function imagesOf(output: S["SessionImagesOutput"]): S["SessionImageOutput"][] {
  const { name, mediaType, width, height, items } = output;
  return items.map((item, index) => ({
    ...item,
    name: `${name}/${index}`,
    type: "image",
    mediaType,
    width,
    height,
  }));
}

export type GGenOutput =
  | GGenAudio
  | GGenBeats
  | GGenCameras
  | GGenCaption
  | GGenClasses
  | GGenDetections
  | GGenEmbedding
  | GGenFaces
  | GGenImage
  | GGenImages
  | GGenIntrinsics
  | GGenPoses
  | GGenRaster
  | GGenShots
  | GGenTracks
  | GGenTrajectories
  | GGenTranscript
  | GGenVideo;
