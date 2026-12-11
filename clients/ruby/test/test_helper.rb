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
end
