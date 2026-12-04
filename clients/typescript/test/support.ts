import { mkdir, mkdtemp, symlink } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { platform } from "../src/binary.ts";

export const root = fileURLToPath(new URL("../../../", import.meta.url));
export const binary = process.env.GGEN_BIN ?? join(root, "target/debug/ggen");

export function temp(prefix: string): Promise<string> {
  return mkdtemp(join(tmpdir(), `ggen-${prefix}-`));
}

/** A `binaryDir` whose cpu backend, and metal on Apple Silicon, link to the binary under test. */
export async function binaryDir(): Promise<string> {
  const dir = await temp("bin");
  const backends = platform() === "darwin-arm64" ? ["cpu", "metal"] : ["cpu"];
  for (const backend of backends) {
    const bin = join(dir, `${platform()}-${backend}`, "bin");
    await mkdir(bin, { recursive: true });
    await symlink(binary, join(bin, process.platform === "win32" ? "ggen.exe" : "ggen"));
  }
  return dir;
}
