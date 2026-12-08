# frozen_string_literal: true

# Checked by Steep, not run: the generated signatures type each kind's outputs.
GGen.open(engine: "fake") do |ggen|
  image = ggen.generate("krea2/image.generate", inputs: { prompt: "A teapot.", width: 1280, height: 720 })
  image[:image].save("teapot.png")
  image.fetch("image").width
  image.each { |name, output| puts name, output.media_type } if image.key?(:image)
  image.map(&:first).first&.to_s

  speech = ggen.submit("qwen3_tts/audio.speech", inputs: { prompt: "Hello.", audios: ["voice.wav"] }) do |progress|
    progress.stage&.upcase
  end
  speech.result[:audio].sample_rate

  video = ggen.generate("ltx2/video.generate", inputs: { prompt: "Steam.", width: 768, height: 448 })
  video[:video].audio&.channels

  steam = { prompt: "Steam.", width: 768, height: 448 }
  frames = ggen.generate("ltx2/video.generate", inputs: steam, formats: { images: "png" })
  frames[:frames].items.first&.save("frame.png")
  frame = ggen.generate("ltx2/video.generate", inputs: steam, formats: { image: "png", frame: 3 })
  frame[:image].save("frame.png")
  audio = ggen.generate("ltx2/video.generate", inputs: steam, formats: { audio: "ogg" })
  audio[:audio].channels
  either = ggen.generate("ltx2/video.generate", inputs: steam, formats: ENV.key?("FRAMES") ? { images: "png" } : {})
  either.fetch(:video) if either.is_a?(GGen::Kinds::Ltx2VideoGenerate)

  ggen.fetch("krea2/image.generate", components: { lora: [] }) { |progress| progress.total&.succ }

  any = ggen.generate(ENV.fetch("KIND"), inputs: {})
  any[:image]
end

GGen.bundle(models: ["krea2/image.generate", { kind: "qwen3_tts/audio.speech", components: {} }],
            platform: "windows-x86_64", backends: %w[vulkan cpu], binary_dir: "dist/ggen",
            model_dir: "dist/models") do |kind, progress|
  puts kind, progress.completed
end

GGen.serve(engine: "fake", host: "0.0.0.0", port: 8080, api_key: "secret") do |server|
  GGen.open(url: server.url, api_key: "secret") { |ggen| ggen.health[:backend] }
  server.port.succ
end
server = GGen.serve(backend: "cpu")
server.wait
server.close
