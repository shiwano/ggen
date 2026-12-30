import { readFile, writeFile } from "node:fs/promises";

type Outputs = Record<string, { type: string; required: boolean }>;

interface Schema {
  $ref?: string;
  description?: string;
  type?: string | string[];
  enum?: unknown[];
  properties?: Record<string, Schema>;
  required?: string[];
  items?: Schema;
  "x-outputs"?: Outputs;
  "x-format-outputs"?: { name: string; outputs: Outputs }[];
  "x-media-inputs"?: string[];
  discriminator?: { mapping: Record<string, string> };
}

const document = JSON.parse(
  await readFile(new URL("../../../openapi.json", import.meta.url), "utf8"),
) as { components: { schemas: Record<string, Schema> } };
const schemas = document.components.schemas;
const refName = (ref: string) => ref.split("/").pop()!;

/** Each output type with its class and the schema of its event. */
const outputTypes = Object.entries(schemas.SessionOutput!.discriminator!.mapping).map(
  ([type, ref]) => {
    const schema = refName(ref);
    return { type, schema, name: schema.replace(/^Session(.*)Output$/, "$1") };
  },
);
const classes = Object.fromEntries(outputTypes.map(({ type, name }) => [type, `GGen${name}`]));

const fields = (outputs: Outputs) =>
  Object.entries(outputs)
    .map(([output, { type, required }]) => `${output}${required ? "" : "?"}: ${classes[type]}`)
    .join("; ");

const kinds: string[] = [];
const media: string[] = [];
for (const [kind, ref] of Object.entries(schemas.JobRequest!.discriminator!.mapping)) {
  if (kind === "fetch") continue;
  const name = refName(ref);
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
    `import { ${Object.values(classes).join(", ")} } from "./outputs.ts";`,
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
    "export const outputClasses = {",
    ...Object.entries(classes).map(([type, name]) => `  ${type}: ${name},`),
    "};",
    "",
  ].join("\n"),
);

function doc(indent: string, text: string | undefined): string[] {
  return text === undefined ? [] : [`${indent}/** ${text} */`];
}

function typeName(schema: Schema): string {
  if (schema.enum) return schema.enum.map((value) => JSON.stringify(value)).join(" | ");
  if (schema.type === "integer" || schema.type === "number") return "number";
  if (schema.type === "string") return "string";
  if (schema.type === "object" && schema.properties) {
    const properties = Object.entries(schema.properties).map(([key, property]) => {
      return `${key}${schema.required?.includes(key) ? "" : "?"}: ${typeName(property)}`;
    });
    return `{ ${properties.join("; ")} }`;
  }
  throw new Error(`unsupported schema ${JSON.stringify(schema)}`);
}

/** The schemas that `name` holds, at any depth, before those that hold them. */
function held(name: string): string[] {
  const refs = [...JSON.stringify(schemas[name]).matchAll(/"\$ref":"([^"]+)"/g)];
  return refs.flatMap(([, ref]) => [...held(refName(ref!)), refName(ref!)]);
}

const fileKeys = ["name", "mediaType", "size", "sha256", "file"];
const exported = new Set<string>();
const outputs: string[] = [];

for (const { schema: event, name } of outputTypes) {
  const schema = schemas[event]!;
  const properties = schema.properties!;
  const constructor = `  constructor(output: S["${event}"], moves?: Moves) {`;
  if (properties.mediaType!.enum!.includes("application/json")) {
    for (const part of held(name)) {
      if (!exported.has(part)) outputs.push(`export type GGen${part} = S["${part}"];`, "");
      exported.add(part);
    }
    outputs.push(
      `export type GGen${name}Content = S["${name}"];`,
      "",
      `export class GGen${name} extends GGenContentFile<GGen${name}Content> {`,
      constructor,
      "    super(output, moves);",
      "  }",
      "}",
      "",
    );
    continue;
  }
  const isFile = properties.file !== undefined;
  const fields = Object.entries(properties).filter(
    ([key]) => key !== "type" && !(isFile && fileKeys.includes(key)),
  );
  outputs.push(
    ...doc("", schema.description),
    `export class GGen${name}${isFile ? " extends GGenFile" : ""} {`,
    ...fields.flatMap(([key, property]) => {
      const type = key === "items" ? "GGenImage[]" : typeName(property);
      const optional = schema.required!.includes(key) ? "" : " | undefined";
      return [...doc("  ", property.description), `  readonly ${key}: ${type}${optional};`];
    }),
    "",
    constructor,
    ...(isFile ? ["    super(output, moves);"] : []),
    ...fields.map(([key]) =>
      key === "items"
        ? `    this.items = imagesOf(output).map((item) => new GGenImage(item, moves));`
        : `    this.${key} = output.${key};`,
    ),
    "  }",
    "}",
    "",
  );
}

await writeFile(
  new URL("../src/outputs.ts", import.meta.url),
  [
    "// Generated from openapi.json by scripts/generate.ts.",
    'import { GGenContentFile, GGenFile, type Moves } from "./file.ts";',
    'import type { components } from "./openapi.ts";',
    "",
    'type S = components["schemas"];',
    "",
    ...outputs,
    "/** The items of `output`, each as an output of its own. */",
    'function imagesOf(output: S["SessionImagesOutput"]): S["SessionImageOutput"][] {',
    "  const { name, mediaType, width, height, items } = output;",
    "  return items.map((item, index) => ({",
    "    ...item,",
    "    name: `${name}/${index}`,",
    '    type: "image",',
    "    mediaType,",
    "    width,",
    "    height,",
    "  }));",
    "}",
    "",
    `export type GGenOutput = ${Object.values(classes).join(" | ")};`,
    "",
  ].join("\n"),
);
