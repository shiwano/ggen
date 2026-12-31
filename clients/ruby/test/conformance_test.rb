# frozen_string_literal: true

require_relative "test_helper"

class ConformanceTest < Minitest::Test
  include Support::Outputs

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
      return "\xff" if value["$notUtf8"]
      return Float::NAN if value["$notFinite"]
      return (value["$nested"] - 1).times.reduce([]) { |inner, _| [inner] } if value["$nested"].is_a?(Integer)

      value.transform_values { |v| resolve_media(v) }
    else value
    end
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
    check_outputs(result, expect["outputs"]) if expect["outputs"]
    (expect["contents"] || {}).each { |name, contents| contains(result[name].parse, contents, name) }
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
                ggen.submit(c["kind"], inputs: resolve_media(c["inputs"]),
                                       formats: c["formats"], id: resolve_media(c["id"]), on_log: on_log, &on_progress)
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
