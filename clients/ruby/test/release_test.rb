# frozen_string_literal: true

require_relative "test_helper"

class ReleaseTest < Minitest::Test
  # Downloads the CPU binary of the server version into $GGEN_RESOLVE_DIR and appends
  # GGEN_BIN=<its path> to $GGEN_RESOLVE_ENV, for testing a release against it.
  def test_resolve_the_released_binary
    dir = ENV.fetch("GGEN_RESOLVE_DIR", "")
    skip "GGEN_RESOLVE_DIR is not set" if dir.empty?
    resolved = GGen::Binary.resolve(backend: "cpu", binary_dir: dir)
    File.write(ENV.fetch("GGEN_RESOLVE_ENV"), "GGEN_BIN=#{resolved.path}\n", mode: "a")
  end
end
