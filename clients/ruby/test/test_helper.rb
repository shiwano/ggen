# frozen_string_literal: true

$LOAD_PATH.unshift(File.expand_path("../lib", __dir__))
require "ggen"
require "digest"
require "fileutils"
require "json"
require "minitest/autorun"
require "tmpdir"

module Support
  ROOT = File.expand_path("../../..", __dir__)
  BINARY = ENV.fetch("GGEN_BIN", File.join(ROOT, "target/debug/ggen"))
  FAKE_PROVIDER = File.join(ROOT, "target/debug", Gem.win_platform? ? "ggen-fake-provider.exe" : "ggen-fake-provider")
  MEDIA = File.join(ROOT, "tests/conformance/media")

  module_function

  def temp(prefix) = Dir.mktmpdir("ggen-#{prefix}-")

  # A `binary_dir` whose cpu backend, and metal on Apple Silicon, link to the binary under test.
  def binary_dir
    dir = temp("bin")
    platform = GGen::Binary.platform
    (platform == "darwin-arm64" ? %w[cpu metal] : %w[cpu]).each do |backend|
      bin = File.join(dir, GGen::SERVER_VERSION, "#{platform}-#{backend}", "bin")
      FileUtils.mkdir_p(bin)
      File.symlink(BINARY, File.join(bin, Gem.win_platform? ? "ggen.exe" : "ggen"))
    end
    dir
  end

  def snake(key) = key.gsub(/([A-Z])/) { "_#{::Regexp.last_match(1).downcase}" }

  # Whether `actual` matches `expected` as conformance cases define it.
  module Contains
    def attribute(actual, key)
      return actual[key.to_sym] if actual.is_a?(Hash)

      actual.public_send(Support.snake(key))
    end

    def contains(actual, expected, path)
      if expected.is_a?(Hash)
        if expected["$type"] == "integer"
          assert_kind_of Integer, actual, path
          return
        end
        if expected["$type"] == "number"
          assert_kind_of Numeric, actual, path
          return
        end
        if expected["$suffix"].is_a?(Array)
          assert_kind_of Array, actual, path
          assert_equal expected["$suffix"], actual.last(expected["$suffix"].size), path
          return
        end
        refute_nil actual, path
        expected.each { |key, value| contains(attribute(actual, key), value, "#{path}.#{key}") }
        return
      end
      if expected.is_a?(Array) && actual.is_a?(Array)
        assert_equal expected.size, actual.size, "#{path}: size"
        expected.each_with_index { |value, index| contains(actual[index], value, "#{path}[#{index}]") }
        return
      end
      return assert_nil actual, path if expected.nil?

      assert_equal expected, actual, path
    end
  end

  module Outputs
    include Contains

    TYPES = { GGen::Images => "images", GGen::Image => "image", GGen::Audio => "audio", GGen::Video => "video",
              GGen::Transcript => "transcript", GGen::Beats => "beats", GGen::Raster => "raster",
              GGen::Intrinsics => "intrinsics", GGen::Embedding => "embedding",
              GGen::Detections => "detections", GGen::Shots => "shots", GGen::Tracks => "tracks",
              GGen::Poses => "poses", GGen::Faces => "faces", GGen::Caption => "caption",
              GGen::Classes => "classes", GGen::Trajectories => "trajectories", GGen::Cameras => "cameras" }.freeze

    def files(output) = output.is_a?(GGen::Images) ? output.items : [output]

    # Whether `result` holds exactly the outputs `expected`, each of whose files is whole.
    def check_outputs(result, expected)
      assert_equal expected.keys.sort, result.keys.map(&:to_s).sort
      expected.each do |name, metadata|
        output = result[name]
        assert_equal metadata["type"], TYPES[output.class], "#{name}: type"
        contains(output, metadata.except("type"), name)
        files(output).each do |file|
          bytes = File.binread(file.file)
          assert_equal file.size, bytes.bytesize, "#{file.name}: size"
          assert_equal file.sha256, Digest::SHA256.hexdigest(bytes), "#{file.name}: sha256"
        end
      end
    end
  end
end
