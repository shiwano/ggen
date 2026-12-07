# frozen_string_literal: true

# The Ruby example of LIBRARY_API.md, with its files in `dir`.
module Examples
  module_function

  def run(options, dir)
    at = ->(name) { File.join(dir, name) }
    GGen.open(**options) do |ggen|
      result = ggen.generate("krea2/image.generate",
                             inputs: { prompt: "A white ceramic teapot.", width: 1280, height: 720 },
                             params: { seed: 1_234_567 })
      result[:image].save(at["teapot.png"])

      result = ggen.generate("qwen3_tts/audio.speech",
                             inputs: { prompt: "How are you today?", audios: [at["voice.wav"]],
                                       referenceText: "Good morning." })
      result[:audio].save(at["speech.wav"])

      job = ggen.submit("ltx2/video.generate",
                        inputs: { prompt: "Steam rises from the spout.", images: [at["teapot.png"]], width: 768,
                                  height: 448 }) do |progress|
        puts [progress.status, progress.stage, progress.completed, progress.total].join(" ")
      end
      Signal.trap("INT") { job.cancel }
      job.result[:video].save(at["teapot.webm"])
    end
  end
end
