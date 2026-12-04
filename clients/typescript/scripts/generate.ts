import { readFile, writeFile } from "node:fs/promises";

interface Schema {
  properties?: Record<string, Schema>;
  "x-outputs"?: Record<string, { type: "image" | "images" | "audio"; required: boolean }>;
  discriminator?: { mapping: Record<string, string> };
}

const document = JSON.parse(
  await readFile(new URL("../../../openapi.json", import.meta.url), "utf8"),
) as { components: { schemas: Record<string, Schema> } };
const schemas = document.components.schemas;
const classes = { image: "GGenImage", images: "GGenImages", audio: "GGenAudio" } as const;

const kinds: string[] = [];
const media: string[] = [];
for (const [kind, ref] of Object.entries(schemas.JobRequest!.discriminator!.mapping)) {
  if (kind === "fetch") continue;
  const name = ref.split("/").pop()!;
  const schema = schemas[name]!;
  const outputs = Object.entries(schema["x-outputs"]!).map(
    ([output, { type, required }]) => `${output}${required ? "" : "?"}: ${classes[type]}`,
  );
  const video = JSON.stringify(schema.properties?.formats ?? {}).includes('"webm"');
  kinds.push(
    `  ${JSON.stringify(kind)}: {`,
    `    request: S[${JSON.stringify(name)}];`,
    `    outputs: { ${video ? "video: GGenVideo" : outputs.join("; ")} };`,
    `    frameOutputs: ${video ? `{ ${outputs.join("; ")} }` : "never"};`,
    `  };`,
  );
  const keys = Object.entries(schema.properties!.inputs!.properties!)
    .filter(([, field]) => /schemas\/(MediaRef|GuideMedia)"/.test(JSON.stringify(field)))
    .map(([key]) => JSON.stringify(key));
  media.push(`  ${JSON.stringify(kind)}: [${keys.join(", ")}],`);
}

await writeFile(
  new URL("../src/kinds.ts", import.meta.url),
  [
    "// Generated from openapi.json by scripts/generate.ts.",
    'import type { components } from "./openapi.ts";',
    'import type { GGenAudio, GGenImage, GGenImages, GGenVideo } from "./outputs.ts";',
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
