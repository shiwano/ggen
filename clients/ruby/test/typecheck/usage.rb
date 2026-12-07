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

  frames = ggen.generate("ltx2/video.generate", inputs: { prompt: "Steam.", width: 768, height: 448 },
                                                formats: { video: "png", audio: "ogg" })
  frames[:frames].items.first&.save("frame.png")
  frames[:audio].channels

  any = ggen.generate(ENV.fetch("KIND"), inputs: {})
  any[:image]
end
