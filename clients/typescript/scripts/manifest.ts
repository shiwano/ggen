import { readFileSync, writeFileSync } from "node:fs";

const path = new URL("../manifest.json", import.meta.url);
const current = JSON.parse(readFileSync(path, "utf8")) as {
  version: string;
  archives: Record<string, unknown>;
};
const version = process.argv[2] ?? current.version;
if (!/^\d+\.\d+\.\d+$/.test(version)) {
  console.error("usage: npm run manifest -- [<server version>]");
  process.exit(2);
}
if (process.argv[2] === undefined && Object.keys(current.archives).length > 0) process.exit(0);
const url = `https://github.com/shiwano/ggen/releases/download/v${version}/manifest.json`;
const response = await fetch(url);
if (!response.ok) throw new Error(`${url}: HTTP ${response.status}`);
const manifest = (await response.json()) as {
  version: string;
  archives: Record<string, { url: string; sha256: string; size: number }>;
};
if (manifest.version !== version) {
  throw new Error(`${url}: version ${manifest.version}, expected ${version}`);
}
const entries = Object.entries(manifest.archives ?? {});
if (entries.length === 0) throw new Error(`${url}: no archives`);
for (const [key, entry] of entries) {
  if (
    !/^[0-9a-f]{64}$/.test(entry.sha256) ||
    !(entry.size > 0) ||
    !entry.url.startsWith("https://")
  ) {
    throw new Error(`${url}: invalid entry ${key}`);
  }
}
writeFileSync(path, `${JSON.stringify(manifest, null, 2)}\n`);
console.log(`manifest.json: ${version}, ${entries.map(([key]) => key).join(", ")}`);
