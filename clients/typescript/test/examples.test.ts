import assert from "node:assert/strict";
import { copyFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { GGen } from "../src/index.ts";
import { examples } from "./examples.ts";
import { binaryDir, root, temp } from "./support.ts";

test("the LIBRARY_API.md examples run", async () => {
  const [bin, models, dir] = [await binaryDir(), await temp("models"), await temp("examples")];
  try {
    await copyFile(join(root, "tests/conformance/media/voice.wav"), join(dir, "voice.wav"));
    await examples({ binaryDir: bin, modelDir: models, backend: "cpu", engine: "fake" }, dir);
    await using ggen = await GGen.open({
      binaryDir: bin,
      modelDir: models,
      backend: "cpu",
      engine: "fake",
    });
    const video = { inputs: { prompt: "Steam.", width: 64, height: 64 }, params: { length: 9 } };
    const { frames } = await ggen.generate("ltx2/video.generate", {
      ...video,
      formats: { images: "png" },
    });
    const { audio } = await ggen.generate("ltx2/video.generate", {
      ...video,
      formats: { audio: "ogg" },
    });
    assert.equal(frames.items.length, 9);
    assert.equal(audio.mediaType, "audio/ogg");
  } finally {
    for (const d of [bin, models, dir]) await rm(d, { recursive: true, force: true });
  }
});
