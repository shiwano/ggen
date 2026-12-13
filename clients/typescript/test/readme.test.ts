import assert from "node:assert/strict";
import { readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import ts from "typescript";
import { root, temp } from "./support.ts";

const prelude = `import { GGen } from "@shiwano/ggen";
import { join } from "node:path";
declare global {
  namespace NodeJS {
    interface Process {
      resourcesPath: string;
    }
  }
}
`;

test("the TypeScript examples of the READMEs type-check", async () => {
  const blocks: string[] = [];
  for (const readme of ["README.md", "clients/typescript/README.md", "docs/providers/runpod.md"]) {
    const text = await readFile(join(root, readme), "utf8");
    const found = [...text.matchAll(/^```ts\n([\s\S]*?)^```$/gm)].map((m) => m[1]!);
    assert.ok(found.length > 0, readme);
    blocks.push(...found);
  }
  const dir = await temp("readme");
  try {
    const files = await Promise.all(
      blocks.map(async (block, i) => {
        const declared = (name: string) =>
          new RegExp(`\\b(const|let|using)\\s+${name}\\b`).test(block);
        let source = block.replace(/^import .*\n/gm, "");
        if (!declared("ggen")) source = `declare const ggen: GGen;\n${source}`;
        if (!declared("prompt")) source = `declare const prompt: string;\n${source}`;
        const file = join(dir, `block${i}.mts`);
        await writeFile(file, `${prelude}${source}\nexport {};\n`);
        return file;
      }),
    );
    const program = ts.createProgram(files, {
      strict: true,
      noEmit: true,
      target: ts.ScriptTarget.ESNext,
      module: ts.ModuleKind.NodeNext,
      moduleResolution: ts.ModuleResolutionKind.NodeNext,
      allowImportingTsExtensions: true,
      lib: ["lib.esnext.d.ts", "lib.esnext.disposable.d.ts", "lib.dom.d.ts"],
      types: ["node"],
      typeRoots: [join(root, "clients/typescript/node_modules/@types")],
      paths: { "@shiwano/ggen": [join(root, "clients/typescript/src/index.ts")] },
    });
    const errors = ts
      .getPreEmitDiagnostics(program)
      .map((d) => ts.flattenDiagnosticMessageText(d.messageText, "\n"));
    assert.deepEqual(errors, []);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});
