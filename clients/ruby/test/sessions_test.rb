# frozen_string_literal: true

require_relative "test_helper"

class SessionsTest < Minitest::Test
  include Support::Outputs

  CASES = JSON.parse(File.read(File.join(Support::ROOT, "tests/conformance/sessions.json")))["cases"]

  def setup
    @bin = Support.binary_dir
    @dir = Support.temp("sessions")
    @sessions = []
    @servers = []
  end

  def teardown
    @sessions.reverse_each(&:close)
    @servers.reverse_each(&:close)
    [@bin, @dir].each { |dir| FileUtils.rm_rf(dir) }
  end

  def substitute(value)
    case value
    when String then value.gsub("{dir}") { @dir }.gsub("{url}") { @servers.last.url }
    when Array then value.map { |v| substitute(v) }
    when Hash
      return "a" * value["$repeat"] if value.key?("$repeat")

      value.transform_values { |v| substitute(v) }
    else value
    end
  end

  def now = Process.clock_gettime(Process::CLOCK_MONOTONIC)

  def wait_until(message)
    deadline = now + 30
    until yield
      assert_operator now, :<, deadline, message
      sleep 0.01
    end
  end

  def kill(pid)
    Process.kill("KILL", pid)
    wait_until("process #{pid} is still there") do
      Process.kill(0, pid)
      false
    rescue Errno::ESRCH
      true
    end
  end

  def submit(job, &)
    @sessions.last.submit(job["kind"], inputs: job["inputs"], components: job["components"], id: job["id"], &)
  end

  def start(job)
    running = Queue.new
    @started = submit(job) { |p| running << true if p.fraction }
    assert running.pop(timeout: 30), "no progress with a fraction"
  end

  def options(spec) = { binary_dir: @bin, **spec.transform_keys { |key| Support.snake(key).to_sym } }

  def act(step)
    local = { backend: "cpu", engine: "fake", model_dir: File.join(@dir, "models") }
    if (texts = step["write"])
      texts.each do |name, text|
        FileUtils.mkdir_p(File.dirname(File.join(@dir, name)))
        File.write(File.join(@dir, name), text)
      end
    elsif (serve = step["serve"])
      @servers << GGen.serve(**local, **options(serve))
      @servers.last
    elsif (open = step["open"])
      @sessions << GGen.open(**(open.key?("url") ? {} : local), **options(open))
    elsif (job = step["run"])
      submit(job).result
    elsif (job = step["start"])
      start(job)
    elsif step["cancel"]
      @started.cancel
      assert_equal "CANCELLED", assert_raises(GGen::Error) { @started.result }.code
    elsif (target = step["kill"])
      kill({ "session" => @sessions, "server" => @servers }.fetch(target).last.pid)
    elsif step["close"]
      @sessions.pop.close
    elsif step["closeServer"]
      @servers.last.close
    elsif step["waitServer"]
      @servers.last.wait
    else
      flunk "no action in #{step}"
    end
  end

  def check(step)
    expect = step["expect"] || {}
    expected = expect["cancelled"] ? { "code" => "CANCELLED" } : expect["error"]
    if expected
      error = assert_raises(GGen::Error) { act(step) }
      assert_equal expected["code"], error.code, error.message
      assert_equal expected["field"], error.field if expected.key?("field")
      assert_match Regexp.new(expected["stderr"]), error.stderr.to_s if expected.key?("stderr")
      return
    end
    value = act(step)
    assert_match Regexp.new(expect["url"]), value.url if expect["url"]
    check_outputs(value, expect["outputs"]) if expect["outputs"]
    return unless expect["expires"]

    value.to_h.values.flat_map { |output| files(output) }.map(&:file).each do |file|
      wait_until("#{file} outlived output_ttl") { !File.exist?(file) }
    end
  end

  CASES.each do |c|
    define_method("test_#{c['name']}") do
      c["steps"].each { |step| check(substitute(step)) }
    end
  end
end
