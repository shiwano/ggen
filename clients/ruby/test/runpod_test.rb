# frozen_string_literal: true

require_relative "test_helper"
require "net/http"
require "open3"

class RunpodTest < Minitest::Test
  include Support::Contains

  KEY = "conformance-key"
  CASES = JSON.parse(File.read(File.join(Support::ROOT, "tests/conformance/runpod.json")))["cases"]

  # `ggen-fake-provider runpod`, which `ggen` points at through `ENV` until `close`.
  class Fake
    def initialize
      @stdin, @stdout, @wait = Open3.popen2(Support::FAKE_PROVIDER, "runpod", "--ggen", Support::BINARY,
                                            "--api-key", KEY, "--lease-ttl", "1")
      started = JSON.parse(@stdout.gets)
      @control = URI(started.fetch("control"))
      env = started.fetch("env").merge("RUNPOD_API_KEY" => KEY)
      @saved = env.keys.to_h { |name| [name, ENV.fetch(name, nil)] }
      ENV.update(env)
    end

    def call(method, path, body = nil)
      uri = URI.join("#{@control}/", path)
      request = Net::HTTP.const_get(method.capitalize).new(uri)
      request.body = JSON.generate(body) unless body.nil?
      response = Net::HTTP.start(uri.host, uri.port) { |http| http.request(request) }
      raise "#{method} #{path}: #{response.code} #{response.body}" unless response.code == "200"

      JSON.parse(response.body, symbolize_names: true)
    end

    def pods = call("GET", "instances")

    def close
      ENV.update(@saved)
      @stdin.close
      @wait.value
      @stdout.close
    end
  end

  def setup
    @bin = Support.binary_dir
    @models = Support.temp("models")
  end

  def teardown
    [@bin, @models].each { |dir| FileUtils.rm_rf(dir) }
  end

  def contains_all(actual, expected, path)
    assert_kind_of Array, actual, path
    assert_equal expected.size, actual.size, "#{path}: #{actual}"
    expected.each_with_index { |item, i| contains(actual[i], item, "#{path}[#{i}]") }
  end

  def step(step, sessions, fake)
    if step["fake"]
      fake.call("PATCH", "state", step["fake"])
      {}
    elsif (open = step["open"])
      runpod = { gpu: open["gpu"], name: open["name"], container_disk: open["containerDisk"],
                 unused_timeout: open["unusedTimeout"], api_key: open["apiKey"] }.compact
      provision = []
      on_provision = ->(p) { provision << p.status unless provision.last == p.status }
      sessions << GGen.open(binary_dir: @bin, runpod: runpod, api_key: open["ggenApiKey"], hf_token: open["hfToken"],
                            civitai_token: open["civitaiToken"], on_provision: on_provision)
      { provision: provision }
    elsif (connect = step["connect"])
      instance = GGen.instances(binary_dir: @bin).find { |i| i.name == connect["name"] }
      refute_nil instance, "no instance named #{connect['name']}"
      sessions << GGen.open(binary_dir: @bin, url: instance.url, api_key: connect["ggenApiKey"])
      {}
    elsif (generate = step["generate"])
      { outputs: sessions.last.generate(generate["kind"], inputs: generate["inputs"]).to_h }
    elsif step["close"]
      sessions.pop.close
      {}
    elsif (instances = step["instances"])
      { instances: GGen.instances(binary_dir: @bin, runpod_api_key: instances["apiKey"]) }
    elsif (stop = step["stop"])
      { stopped: GGen.stop_instances(stop["names"], force: stop["force"] || false, binary_dir: @bin,
                                                    runpod_api_key: stop["apiKey"]) }
    else
      raise "no action in #{step}"
    end
  end

  def check(step, sessions, fake, at)
    expect = step["expect"] || {}
    result = begin
      step(step, sessions, fake).tap { assert_nil expect["error"], "#{at}: expected a failure" }
    rescue GGen::Error => e
      raise unless expect["error"]

      assert_equal expect["error"]["code"], e.code, "#{at}: #{e.message}"
      assert_match Regexp.new(expect["error"]["message"]), e.message if expect["error"]["message"]
      {}
    end
    assert_equal expect["provision"], result[:provision], at if expect["provision"]
    contains(result[:outputs], expect["outputs"], "#{at}.outputs") if expect["outputs"]
    contains_all(result[:instances], expect["instances"], "#{at}.instances") if expect["instances"]
    contains_all(result[:stopped], expect["stopped"], "#{at}.stopped") if expect["stopped"]
    contains_all(fake.call("GET", "created"), expect["created"], "#{at}.created") if expect["created"]
    contains_all(fake.pods, expect["pods"], "#{at}.pods") if expect["pods"]
  end

  CASES.each do |c|
    define_method("test_#{c['name']}") do
      fake = Fake.new
      sessions = []
      begin
        c["steps"].each_with_index { |s, i| check(s, sessions, fake, "step #{i}") }
      ensure
        sessions.reverse_each(&:close)
        fake.close
      end
    end
  end

  def test_the_pod_of_a_session_that_exits_unexpectedly_stops_once_its_lease_expires
    fake = Fake.new
    fake.call("PATCH", "state", { placeable: ["A"] })
    ggen = GGen.open(binary_dir: @bin, runpod: { gpu: "A", name: "crash" })
    Process.kill("KILL", ggen.pid)
    ggen.close
    assert_equal 1, fake.pods.size
    sleep 1.5
    stopped = GGen.stop_instances(["crash"], binary_dir: @bin)
    assert_equal ["crash"], stopped.map(&:name)
    assert_empty fake.pods
  ensure
    fake&.close
  end

  def test_an_on_provision_that_raises_fails_open_and_the_pod_is_stopped
    fake = Fake.new
    fake.call("PATCH", "state", { placeable: ["A"] })
    raised = RuntimeError.new("from on_provision")
    error = assert_raises(RuntimeError) do
      GGen.open(binary_dir: @bin, runpod: { gpu: "A" }, on_provision: ->(_) { raise raised })
    end
    assert_same raised, error
    100.times do
      break if fake.pods.empty?

      sleep 0.1
    end
    assert_empty fake.pods
  ensure
    fake&.close
  end

  def test_an_interrupted_open_stops_the_pod_it_created
    fake = Fake.new
    fake.call("PATCH", "state", { placeable: ["A"], startingReads: 1000 })
    starting = Queue.new
    opener = Thread.new do
      Thread.current.report_on_exception = false
      GGen.open(binary_dir: @bin, runpod: { gpu: "A" }, on_provision: lambda { |p|
        starting << true if p.status == "starting"
      })
    end
    starting.pop
    assert_equal 1, fake.pods.size
    opener.raise(Interrupt)
    assert_raises(Interrupt) { opener.join }
    assert_empty fake.pods
  ensure
    fake&.close
  end

  def test_options_of_another_mode_or_out_of_range_are_input_invalid_on_their_field
    [
      [{ runpod: { gpu: "A" }, model_dir: @models }, "model_dir"],
      [{ runpod: { gpu: "A" }, url: "http://x" }, "url"],
      [{ runpod: { gpu: "A", name: "Bad" } }, "runpod.name"],
      [{ runpod: { gpu: [] } }, "runpod.gpu"],
      [{ runpod: { gpu: ["A", ""] } }, "runpod.gpu"],
      [{ runpod: { gpu: "A", container_disk: 0 } }, "runpod.container_disk"],
      [{ runpod: { gpu: "A", unused_timeout: 59 } }, "runpod.unused_timeout"],
      [{ runpod: { gpu: "A", unused_timeout: 60.5 } }, "runpod.unused_timeout"],
      [{ runpod: { gpu: "A", containerDisk: 20 } }, "runpod.containerDisk"],
      [{ on_provision: ->(_) {} }, "on_provision"],
      [{ url: "http://x", on_provision: ->(_) {} }, "on_provision"]
    ].each do |options, field|
      error = assert_raises(GGen::Error) { GGen.open(binary_dir: @bin, **options) }
      assert_equal ["INPUT_INVALID", field], [error.code, error.field], options.inspect
    end
    error = assert_raises(GGen::Error) { GGen.stop_instances(%w[ok Bad], binary_dir: @bin) }
    assert_equal %w[INPUT_INVALID names], [error.code, error.field]
  end
end
