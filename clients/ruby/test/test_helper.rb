# frozen_string_literal: true

$LOAD_PATH.unshift(File.expand_path("../lib", __dir__))
require "ggen"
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

  # Starts `ggen serve` with `args`; yields its port, then ends it.
  def serve(args, env = {})
    IO.popen(env, [BINARY, "serve", "--exit-on-stdin-eof", *args], "r+") do |server|
      yield JSON.parse(server.gets).fetch("port")
    ensure
      server.close_write
      Process.wait(server.pid)
    end
  end

  # Whether `actual` matches `expected` as conformance cases define it.
  module Contains
    def attribute(actual, key)
      return actual[key.to_sym] if actual.is_a?(Hash)

      actual.public_send(key.gsub(/([A-Z])/) { "_#{::Regexp.last_match(1).downcase}" })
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
end
