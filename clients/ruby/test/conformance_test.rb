# frozen_string_literal: true

require_relative "test_helper"
require "digest"

class ConformanceTest < Minitest::Test
  include Support::Contains

  DIR = File.join(Support::ROOT, "tests/conformance")
  CASES = JSON.parse(File.read(File.join(DIR, "cases.json")))["cases"]

  class << self
    attr_accessor :ggen
  end

  dirs = [Support.binary_dir, Support.temp("models")]
  self.ggen = GGen.open(binary_dir: dirs[0], model_dir: dirs[1], backend: "cpu", engine: "fake")
  Minitest.after_run do
    ggen.close
    dirs.each { |d| FileUtils.rm_rf(d) }
  end

  def resolve_media(value)
    case value
    when Array then value.map { |v| resolve_media(v) }
    when Hash
      return File.join(DIR, "media", value["$media"]) if value["$media"].is_a?(String)
      return value["$relative"] if value["$relative"].is_a?(String)
      return (value["$nested"] - 1).times.reduce([]) { |inner, _| [inner] } if value["$nested"].is_a?(Integer)

      value.transform_values { |v| resolve_media(v) }
    else value
    end
  end

  def type_of(output)
    { GGen::Images => "images", GGen::Image => "image", GGen::Audio => "audio", GGen::Video => "video",
      GGen::Transcript => "transcript", GGen::Beats => "beats", GGen::Raster => "raster",
      GGen::Intrinsics => "intrinsics", GGen::Embedding => "embedding",
      GGen::Detections => "detections", GGen::Shots => "shots", GGen::Tracks => "tracks",
      GGen::Poses => "poses", GGen::Faces => "faces", GGen::Caption => "caption",
      GGen::Classes => "classes", GGen::Trajectories => "trajectories", GGen::Cameras => "cameras" }
      .find { |klass, _| output.instance_of?(klass) }&.last
  end

  def check_file(file)
    bytes = File.binread(file.file)
    assert_equal file.size, bytes.bytesize, "#{file.name}: size"
    assert_equal file.sha256, Digest::SHA256.hexdigest(bytes), "#{file.name}: sha256"
  end

  def check_error(error, expected, logged)
    assert_equal expected["code"], error.code
    assert_equal expected["field"], error.field if expected.key?("field")
    assert_equal expected["message"], error.message if expected.key?("message")
    return unless expected["log"]

    refute_empty error.log.to_a, "log"
    assert_equal error.log, logged
  end

  def check_result(result, expect, progress)
    if expect["outputs"]
      assert_equal expect["outputs"].keys.sort, result.keys.map(&:to_s).sort
      expect["outputs"].each do |name, metadata|
        output = result[name]
        rest = metadata.except("type")
        assert_equal metadata["type"], type_of(output), "#{name}: type"
        contains(output, rest, name)
        (output.is_a?(GGen::Images) ? output.items : [output]).each { |file| check_file(file) }
      end
    end
    if expect["transcript"]
      output = result[:transcript]
      assert_instance_of GGen::Transcript, output, "transcript: type"
      contains(output.read, expect["transcript"], "transcript")
    end
    if expect["beats"]
      output = result[:beats]
      assert_instance_of GGen::Beats, output, "beats: type"
      contains(output.read, expect["beats"], "beats")
    end
    if expect["intrinsics"]
      output = result[:intrinsics]
      assert_instance_of GGen::Intrinsics, output, "intrinsics: type"
      contains(output.read, expect["intrinsics"], "intrinsics")
    end
    if expect["embedding"]
      output = result[:embedding]
      assert_instance_of GGen::Embedding, output, "embedding: type"
      contains(output.read, expect["embedding"], "embedding")
    end
    if expect["detections"]
      output = result[:detections]
      assert_instance_of GGen::Detections, output, "detections: type"
      contains(output.read, expect["detections"], "detections")
    end
    if expect["shots"]
      output = result[:shots]
      assert_instance_of GGen::Shots, output, "shots: type"
      contains(output.read, expect["shots"], "shots")
    end
    if expect["tracks"]
      output = result[:tracks]
      assert_instance_of GGen::Tracks, output, "tracks: type"
      contains(output.read, expect["tracks"], "tracks")
    end
    if expect["poses"]
      output = result[:poses]
      assert_instance_of GGen::Poses, output, "poses: type"
      contains(output.read, expect["poses"], "poses")
    end
    if expect["faces"]
      output = result[:faces]
      assert_instance_of GGen::Faces, output, "faces: type"
      contains(output.read, expect["faces"], "faces")
    end
    if expect["caption"]
      output = result[:caption]
      assert_instance_of GGen::Caption, output, "caption: type"
      contains(output.read, expect["caption"], "caption")
    end
    if expect["classes"]
      output = result[:classes]
      assert_instance_of GGen::Classes, output, "classes: type"
      contains(output.read, expect["classes"], "classes")
    end
    if expect["trajectories"]
      output = result[:trajectories]
      assert_instance_of GGen::Trajectories, output, "trajectories: type"
      contains(output.read, expect["trajectories"], "trajectories")
    end
    if expect["cameras"]
      output = result[:cameras]
      assert_instance_of GGen::Cameras, output, "cameras: type"
      contains(output.read, expect["cameras"], "cameras")
    end
    contains(result.request, expect["request"], "request") if expect["request"]
    return unless expect["progress"]

    matched = progress.any? do |p|
      contains(p, expect["progress"], "progress")
      true
    rescue Minitest::Assertion
      false
    end
    assert matched, "no progress matches #{expect['progress']}"
  end

  CASES.each do |c|
    define_method("test_#{c['name']}") do
      cwd = Dir.pwd if c["cwd"]
      Dir.chdir(File.join(DIR, c["cwd"])) if cwd
      progress = []
      logged = []
      job = nil
      on_progress = lambda do |p|
        progress << p
        job&.cancel if c["cancel"] == "onProgress" && p.fraction
      end
      on_log = ->(record) { logged << record }
      ggen = self.class.ggen
      start = lambda do
        job = if c["fetch"]
                ggen.submit_fetch(c["fetch"], components: c["components"], verify: c["verify"] || false,
                                              on_log: on_log, &on_progress)
              else
                ggen.submit(c["kind"], inputs: resolve_media(c["inputs"]), params: c["params"] || {},
                                       formats: c["formats"], id: c["id"], on_log: on_log, &on_progress)
              end
      end
      expect = c["expect"]
      if expect["error"] || expect["cancelled"]
        error = assert_raises(GGen::Error) { start.call.result }
        expected = expect["cancelled"] ? { "code" => "CANCELLED" } : expect["error"]
        check_error(error, expected, logged)
        return
      end
      result = start.call.result
      check_result(result, expect, progress) unless c["fetch"]
    ensure
      Dir.chdir(cwd) if cwd
    end
  end
end
