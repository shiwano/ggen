import { readFile, writeFile } from "node:fs/promises";

type Outputs = Record<string, { type: keyof typeof classes; required: boolean }>;

interface Schema {
  "x-outputs"?: Outputs;
  "x-format-outputs"?: { name: string; outputs: Outputs }[];
  "x-media-inputs"?: string[];
  discriminator?: { mapping: Record<string, string> };
}

const document = JSON.parse(
  await readFile(new URL("../../../openapi.json", import.meta.url), "utf8"),
) as { components: { schemas: Record<string, Schema> } };
const schemas = document.components.schemas;
const classes = {
  image: "GGenImage",
  images: "GGenImages",
  audio: "GGenAudio",
  video: "GGenVideo",
  transcript: "GGenTranscript",
  beats: "GGenBeats",
  raster: "GGenRaster",
  intrinsics: "GGenIntrinsics",
  embedding: "GGenEmbedding",
  detections: "GGenDetections",
  shots: "GGenShots",
  tracks: "GGenTracks",
  poses: "GGenPoses",
  faces: "GGenFaces",
  caption: "GGenCaption",
  classes: "GGenClasses",
  trajectories: "GGenTrajectories",
  cameras: "GGenCameras",
} as const;

const fields = (outputs: Outputs) =>
  Object.entries(outputs)
    .map(([output, { type, required }]) => `${output}${required ? "" : "?"}: ${classes[type]}`)
    .join("; ");

const kinds: string[] = [];
const media: string[] = [];
for (const [kind, ref] of Object.entries(schemas.JobRequest!.discriminator!.mapping)) {
  if (kind === "fetch") continue;
  const name = ref.split("/").pop()!;
  const schema = schemas[name]!;
  const variants = (schema["x-format-outputs"] ?? []).map(
    ({ name, outputs }) => `      ${name}: { ${fields(outputs)} };`,
  );
  kinds.push(
    `  ${JSON.stringify(kind)}: {`,
    `    request: S[${JSON.stringify(name)}];`,
    `    outputs: { ${fields(schema["x-outputs"]!)} };`,
    ...(variants.length
      ? ["    formatOutputs: {", ...variants, "    };"]
      : ["    formatOutputs: {};"]),
    `  };`,
  );
  const keys = schema["x-media-inputs"]!.map((key) => JSON.stringify(key));
  media.push(`  ${JSON.stringify(kind)}: [${keys.join(", ")}],`);
}

await writeFile(
  new URL("../src/kinds.ts", import.meta.url),
  [
    "// Generated from openapi.json by scripts/generate.ts.",
    'import type { components } from "./openapi.ts";',
    "import type {",
    "  GGenAudio,",
    "  GGenBeats,",
    "  GGenCameras,",
    "  GGenCaption,",
    "  GGenClasses,",
    "  GGenDetections,",
    "  GGenEmbedding,",
    "  GGenFaces,",
    "  GGenImage,",
    "  GGenImages,",
    "  GGenIntrinsics,",
    "  GGenPoses,",
    "  GGenRaster,",
    "  GGenShots,",
    "  GGenTracks,",
    "  GGenTrajectories,",
    "  GGenTranscript,",
    "  GGenVideo,",
    '} from "./outputs.ts";',
    "",
    'type S = components["schemas"];',
    "",
    "export interface GGenKinds {",
    ...kinds,
    "}",
    "",
    "export const mediaInputs: Readonly<Record<string, readonly string[]>> = {",
    ...media,
    "};",
    "",
  ].join("\n"),
);
