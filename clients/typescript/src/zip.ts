import { createReadStream, createWriteStream } from "node:fs";
import { chmod, mkdir, open, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { pipeline } from "node:stream/promises";
import { createInflateRaw } from "node:zlib";

export async function extractZip(archive: string, dest: string): Promise<void> {
  const file = await open(archive);
  let directory: Buffer;
  let count: number;
  try {
    const { size } = await file.stat();
    const tailLength = Math.min(size, 65_557);
    const tail = Buffer.alloc(tailLength);
    await file.read(tail, 0, tailLength, size - tailLength);
    const end = tail.lastIndexOf("PK\x05\x06", tailLength - 22, "latin1");
    if (end < 0) throw new Error(`${archive}: not a zip archive`);
    count = tail.readUInt16LE(end + 10);
    const length = tail.readUInt32LE(end + 12);
    const offset = tail.readUInt32LE(end + 16);
    if (count === 0xffff || length === 0xffffffff || offset === 0xffffffff) {
      throw new Error(`${archive}: ZIP64 is not supported`);
    }
    directory = Buffer.alloc(length);
    await file.read(directory, 0, length, offset);
    let at = 0;
    for (let i = 0; i < count; i++) {
      if (at + 46 > directory.length || directory.readUInt32LE(at) !== 0x02014b50) {
        throw new Error(`${archive}: broken central directory`);
      }
      const method = directory.readUInt16LE(at + 10);
      const compressed = directory.readUInt32LE(at + 20);
      const nameLength = directory.readUInt16LE(at + 28);
      const skip = nameLength + directory.readUInt16LE(at + 30) + directory.readUInt16LE(at + 32);
      const mode = (directory.readUInt32LE(at + 38) >>> 16) & 0o777;
      const local = directory.readUInt32LE(at + 42);
      if (at + 46 + nameLength > directory.length) {
        throw new Error(`${archive}: broken central directory`);
      }
      const name = directory.toString("utf8", at + 46, at + 46 + nameLength);
      at += 46 + skip;
      const parts = name.split("/");
      if (
        name.includes("\\") ||
        name.startsWith("/") ||
        parts.some((p) => p === ".." || p.includes(":"))
      ) {
        throw new Error(`${archive}: unsafe entry ${name}`);
      }
      const target = join(dest, ...parts);
      if (name.endsWith("/")) {
        await mkdir(target, { recursive: true });
        continue;
      }
      await mkdir(dirname(target), { recursive: true });
      const header = Buffer.alloc(30);
      await file.read(header, 0, 30, local);
      const data = local + 30 + header.readUInt16LE(26) + header.readUInt16LE(28);
      if (compressed === 0) {
        await writeFile(target, "");
      } else {
        const source = createReadStream(archive, { start: data, end: data + compressed - 1 });
        const sink = createWriteStream(target);
        if (method === 8) await pipeline(source, createInflateRaw(), sink);
        else if (method === 0) await pipeline(source, sink);
        else throw new Error(`${archive}: ${name}: compression method ${method}`);
      }
      if (mode !== 0 && process.platform !== "win32") await chmod(target, mode);
    }
  } finally {
    await file.close();
  }
}
