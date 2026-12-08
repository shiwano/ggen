# frozen_string_literal: true

require_relative "test_helper"
require_relative "examples"

class ExamplesTest < Minitest::Test
  def test_the_library_api_examples_run
    bin = Support.binary_dir
    models = Support.temp("models")
    dir = Support.temp("examples")
    FileUtils.cp(File.join(Support::MEDIA, "voice.wav"), dir)
    options = { binary_dir: bin, model_dir: models, backend: "cpu", engine: "fake" }
    previous = Signal.trap("INT", "DEFAULT")
    begin
      capture_io { Examples.run(options, dir) }
    ensure
      Signal.trap("INT", previous)
    end
    %w[teapot.png speech.wav teapot.webm].each { |name| assert File.size?(File.join(dir, name)), name }
    frames, audio = GGen.open(**options) do |ggen|
      video = { inputs: { prompt: "Steam.", width: 64, height: 64 }, params: { length: 9 } }
      [ggen.generate("ltx2/video.generate", **video, formats: { images: "png" }),
       ggen.generate("ltx2/video.generate", **video, formats: { audio: "ogg" })]
    end
    assert_equal 9, frames[:frames].items.size
    assert_equal "audio/ogg", audio[:audio].media_type
  ensure
    [bin, models, dir].each { |d| FileUtils.rm_rf(d) }
  end
end
