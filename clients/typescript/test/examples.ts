import { join } from "node:path";
import { GGen, type GGenOptions } from "../src/index.ts";

/** The TypeScript example of LIBRARY_API.md, with its files in `dir`. */
export async function examples(options: GGenOptions, dir: string): Promise<void> {
  const at = (name: string) => join(dir, name);
  await using ggen = await GGen.open(options);

  const { image } = await ggen.generate("krea2/image.generate", {
    inputs: { prompt: "A white ceramic teapot.", width: 1280, height: 720 },
    params: { seed: 1234567 },
  });
  await image.save(at("teapot.png"));

  const { audio } = await ggen.generate("qwen3_tts/audio.speech", {
    inputs: {
      prompt: "How are you today?",
      audios: [at("voice.wav")],
      referenceText: "Good morning.",
    },
  });
  await audio.save(at("speech.wav"));

  const controller = new AbortController();
  const { video } = await ggen.generate("ltx2/video.generate", {
    inputs: {
      prompt: "Steam rises from the spout.",
      images: [at("teapot.png")],
      width: 768,
      height: 448,
    },
    onProgress: ({ status, stage, completed, total }) =>
      console.log(status, stage, completed, total),
    signal: controller.signal,
  });
  await video.save(at("teapot.webm"));
}
