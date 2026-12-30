# frozen_string_literal: true

require_relative "test_helper"
require "digest"
require "securerandom"
require "socket"
require "zlib"

class BinariesTest < Minitest::Test
  FIXTURES = JSON.parse(File.read(File.join(Support::ROOT, "tests/conformance/binaries.json")))
  PLATFORM = GGen::Binary.platform
  VERSION = GGen::SERVER_VERSION

  # The release server of the cases.
  class Release
    attr_accessor :manifest
    attr_reader :base, :requests

    def initialize(files)
      @files = files
      @manifest = { status: 404 }
      @requests = []
      @server = TCPServer.new("127.0.0.1", 0)
      @base = "http://127.0.0.1:#{@server.addr[1]}"
      @thread = Thread.new { loop { serve(@server.accept) } }
    end

    def serve(client)
      path = client.gets.to_s.split[1].to_s
      nil until ["\r\n", "\n", nil].include?(client.gets)
      @requests << path
      stalled = path.start_with?("/stalled/")
      status, body = respond(path.sub(%r{\A/stalled/}, "/archives/"))
      client.write("HTTP/1.1 #{status} X\r\nContent-Length: #{body.bytesize}\r\nConnection: close\r\n\r\n")
      client.write(stalled ? body.byteslice(0, body.bytesize / 2) : body)
      client.read if stalled
    rescue SystemCallError
      nil
    ensure
      client.close
    end

    def respond(path)
      return [@manifest[:status], @manifest[:body] || ""] if path == "/v#{VERSION}/manifest.json"
      return [Regexp.last_match(1).to_i, ""] if path =~ %r{\A/status/(\d+)\z}

      body = @files[path]
      body ? [200, body] : [404, ""]
    end
  end

  def self.zip(entries)
    locals = []
    central = []
    offset = 0
    entries.each do |name, data, mode|
      deflater = Zlib::Deflate.new(Zlib::DEFAULT_COMPRESSION, -Zlib::MAX_WBITS)
      body = deflater.deflate(data, Zlib::FINISH)
      deflater.close
      name = name.b
      local = [0x04034b50, 0, 0, 8, 0, 0, 0, body.bytesize, data.bytesize, name.bytesize, 0].pack("VvvvvvVVVvv")
      header = [0x02014b50, 0x0314, 0, 0, 8, 0, 0, 0, body.bytesize, data.bytesize, name.bytesize, 0, 0, 0, 0,
                (0o100000 | mode) << 16, offset].pack("VvvvvvvVVVvvvvvVV")
      locals << local << name << body
      central << header << name
      offset += 30 + name.bytesize + body.bytesize
    end
    directory = central.join
    finish = [0x06054b50, 0, 0, entries.size, entries.size, directory.bytesize, offset, 0].pack("VvvvvVVv")
    [*locals, directory, finish].join
  end

  def self.shell_quote(text) = "'#{text.gsub("'") { "'\\''" }}'"

  def self.script(binary)
    lines = ["#!/bin/sh"]
    lines << "[ $# -eq 0 ] || exit 2" if binary["probe"]
    lines << "exit #{binary['exit']}" if binary.key?("exit")
    devices = (binary["devices"] || []).map { |b| { backend: b, index: 0, name: b, memoryTotal: 1 } }
    lines << "[ \"$1\" = --version ] && { echo \"ggen #{binary['version'] || VERSION}\"; exit; }"
    if binary["print"]
      lines << "echo #{shell_quote(binary['print'])}"
    elsif (session = binary["session"])
      lines << '[ "$1" = session ] || exit 2'
      session["start"].each { |line| lines << "printf '%s\\n' #{shell_quote(JSON.generate(line))}" }
      (session["reply"] || []).each do |answer|
        lines << "read -r line"
        answer.each { |line| lines << "printf '%s\\n' #{shell_quote(JSON.generate(line))}" }
      end
    else
      lines << "echo '#{JSON.generate({ devices: devices })}'"
    end
    "#{lines.join("\n")}\n"
  end

  FILES = {}.tap do |files|
    FIXTURES["binaries"].each { |name, binary| files["/binaries/#{name}"] = script(binary).b }
    FIXTURES["archives"].each do |name, archive|
      entries = archive.map do |path, file|
        next [path, script(FIXTURES["binaries"].fetch(file)), 0o755] if file.is_a?(String)
        next [path, file["text"], 0o644] if file.key?("text")

        [path, SecureRandom.hex((file["random"] + 1) / 2)[0, file["random"]], 0o644]
      end
      files["/archives/#{name}.zip"] = zip(entries)
    end
  end.freeze

  RELEASE = Release.new(FILES)
  RUNNER = Support.binary_dir
  Minitest.after_run { FileUtils.rm_rf(RUNNER) }

  def entry(spec, path)
    return { url: "#{RELEASE.base}/status/#{spec['status']}", sha256: "0" * 64, size: 1 } if spec.is_a?(Hash) &&
                                                                                             spec.key?("status")

    if spec.is_a?(Hash) && spec.key?("stalled")
      return entry(spec["stalled"], path).merge(url: "#{RELEASE.base}/stalled/#{spec['stalled']}.zip")
    end

    name = spec.is_a?(String) ? spec : spec["archive"]
    body = FILES.fetch(path.call(name))
    sha256 = spec.is_a?(String) ? Digest::SHA256.hexdigest(body) : spec["sha256"]
    { url: RELEASE.base + path.call(name), sha256: sha256, size: body.bytesize }
  end

  def manifest(spec)
    archives = spec["archives"].to_h do |backend, archive|
      ["#{PLATFORM}-#{backend}", entry(archive, ->(name) { "/archives/#{name}.zip" })]
    end
    result = { version: spec["version"] || VERSION, archives: archives }
    result[:probes] = { PLATFORM => entry(spec["probe"], ->(name) { "/binaries/#{name}" }) } if spec["probe"]
    JSON.parse(JSON.generate(result))
  end

  def substitute(value, binary_dir)
    case value
    when String
      value.gsub("{platform}", PLATFORM).gsub("{version}", VERSION).gsub("{binaryDir}", binary_dir)
    when Array then value.map { |v| substitute(v, binary_dir) }
    when Hash then value.to_h { |k, v| [substitute(k, binary_dir), substitute(v, binary_dir)] }
    else value
    end
  end

  def with_env(env)
    saved = ENV.to_h
    env.each { |name, value| value.nil? ? ENV.delete(name) : ENV.store(name, value) }
    yield
  ensure
    ENV.replace(saved)
  end

  def prepare(step, binary_dir)
    if (release = step["release"])
      RELEASE.manifest = if release.key?("status")
                           { status: release["status"] }
                         else
                           { status: 200, body: JSON.generate(manifest(release)) }
                         end
    end
    if step["save"]
      FileUtils.mkdir_p(File.join(binary_dir, VERSION))
      File.write(File.join(binary_dir, VERSION, "manifest.json"), JSON.generate(manifest(step["save"])))
    end
    (step["write"] || {}).each do |path, text|
      FileUtils.mkdir_p(File.dirname(File.join(binary_dir, path)))
      File.write(File.join(binary_dir, path), text)
    end
    FileUtils.rm_rf(File.join(binary_dir, step["remove"])) if step["remove"]
    (step["age"] || {}).each do |path, seconds|
      at = Time.now - seconds
      File.utime(at, at, File.join(binary_dir, path))
    end
  end

  def call(step, binary_dir, reports, sessions, thrown)
    throws = (step["resolve"] || step["listDevices"] || {})["throw"]
    options = { binary_dir: binary_dir, releases: RELEASE.base, on_download: lambda { |p|
      raise thrown if throws

      reports << [p, Process.clock_gettime(Process::CLOCK_MONOTONIC, :float_millisecond)]
    } }
    if (resolve = step["resolve"])
      GGen::Binary.resolve(**options, backend: resolve["backend"], download: resolve.fetch("download", true),
                                      prune_binaries: resolve.fetch("pruneBinaries", true),
                                      idle_timeout: resolve.fetch("idleTimeout", 60_000) / 1000.0)
    elsif (list = step["listDevices"])
      GGen::Binary.list_devices(**options, download: list.fetch("download", true))
    elsif (open = step["open"])
      GGen::Binary.resolve(**options, backend: open["backend"])
      sessions << GGen.open(binary_dir: binary_dir, backend: open["backend"])
    elsif step["instances"]
      GGen.instances(binary_dir: binary_dir)
    elsif (spec = step["run"])
      sessions.last.run(spec["kind"], inputs: spec["inputs"], id: spec["id"])
    elsif (bundle = step["bundle"])
      run_bundle(bundle, binary_dir)
    elsif (default = step["defaultBinaryDir"])
      with_env(default["env"]) { GGen::Binary::Resolved.new(path: GGen::Binary.default_binary_dir, backend: nil) }
    end
  end

  def run_bundle(bundle, binary_dir)
    model_dir = Support.temp("models")
    runner = { binary_dir: RUNNER, backend: "cpu", releases: RELEASE.base, engine: "fake" }
    models = bundle["models"]&.map { |m| m.is_a?(Hash) ? m.transform_keys(&:to_sym) : m }
    GGen.bundle_with(runner, models: models, platform: bundle["platform"],
                             backends: bundle["backends"], binary_dir: bundle["backends"] && binary_dir,
                             model_dir: model_dir, verify: bundle["verify"] || false)
  ensure
    FileUtils.rm_rf(model_dir)
  end

  def run_step(step, binary_dir, sessions)
    prepare(step, binary_dir)
    RELEASE.requests.clear
    reports = []
    thrown = GGen::Error.new("INTERNAL", "thrown by on_download")
    value = nil
    error = nil
    begin
      value = call(step, binary_dir, reports, sessions, thrown)
    rescue StandardError => e
      error = e
    end
    expect = step["expect"] || {}
    if expect["thrown"]
      assert_same thrown, error
    elsif expect["error"]
      assert_kind_of GGen::Error, error
      assert_equal expect["error"]["code"], error.code
      assert_match Regexp.new(expect["error"]["message"]), error.message if expect["error"]["message"]
    elsif error
      raise error
    end
    check_downloads(expect, reports)
    check(step, expect, value, binary_dir)
  end

  def check_downloads(expect, reports)
    if expect["downloaded"]
      size = FILES.fetch("/archives/#{expect['downloaded']}.zip").bytesize
      assert_equal [size, size], [reports.last&.first&.completed, reports.last&.first&.total]
    end
    return unless expect["throttled"]

    first = reports.first&.first
    assert first && first.completed < first.total, "the first report precedes the end"
    (1...(reports.size - 1)).each do |i|
      gap = reports[i][1] - reports[i - 1][1]
      assert_operator gap, :>=, 250, "report #{i} came #{gap} ms after the one before"
    end
  end

  def check(step, expect, value, binary_dir)
    assert_equal expect["backend"], value.backend if expect.key?("backend")
    if expect.key?("path")
      assert_equal File.expand_path(expect["path"]), File.expand_path(value.path)
      assert File.executable?(value.path) if step["resolve"] && !Gem.win_platform?
    end
    if expect["devices"]
      devices = expect["devices"].map { |b| GGen::Device.new(backend: b, index: 0, name: b, memory_total: 1) }
      assert_equal devices, value
    end
    (expect["files"] || {}).each do |path, text|
      assert_equal text, File.read(File.join(binary_dir, path)), path
    end
    assert_equal expect["requests"], RELEASE.requests if expect["requests"]
    (expect["entries"] || {}).each do |dir, entries|
      actual = Dir.exist?(File.join(binary_dir, dir)) ? Dir.children(File.join(binary_dir, dir)) : []
      assert_equal entries.sort, actual.sort, dir
    end
    return unless expect["saved"]

    assert_equal manifest(expect["saved"]), JSON.parse(File.read(File.join(binary_dir, VERSION, "manifest.json")))
  end

  FIXTURES["cases"].each do |c|
    define_method("test_#{c['name']}") do
      skip "not on #{PLATFORM}" if (c["skip"] || []).any? { |prefix| PLATFORM.start_with?(prefix) }
      dir = Support.temp("binaries")
      RELEASE.manifest = { status: 404 }
      sessions = []
      begin
        c["steps"].each { |step| run_step(substitute(step, dir), dir, sessions) }
      ensure
        sessions.reverse_each(&:close)
        FileUtils.rm_rf(dir)
      end
    end
  end

  def test_a_binary_whose_path_has_a_space_runs_without_arguments
    dir = Support.temp("with space")
    probe = File.join(dir, "a probe")
    File.write(probe, self.class.script({ "devices" => ["cpu"], "probe" => true }))
    File.chmod(0o755, probe)
    assert_equal ["cpu"], GGen::Binary.probe_devices(probe).map(&:backend)
  ensure
    FileUtils.rm_rf(dir)
  end

  def test_a_download_that_gets_no_response_is_not_requested_again
    server = TCPServer.new("127.0.0.1", 0)
    path = File.join(dir = Support.temp("silent"), "archive.zip")
    entry = { "url" => "http://127.0.0.1:#{server.addr[1]}/archive.zip" }
    assert_raises(Net::ReadTimeout) { GGen::Binary.fetch_archive(entry, path, idle_timeout: 0.2) }
    server.accept.close
    assert_raises(IO::WaitReadable) { server.accept_nonblock }
  ensure
    server&.close
    FileUtils.rm_rf(dir)
  end

  def test_a_saved_manifest_with_invalid_utf8_is_unreadable
    dir = Support.temp("manifest")
    entry = %({"url":"http://a/\xff","sha256":"#{'0' * 64}","size":1})
    File.binwrite(File.join(dir, "manifest.json"), %({"version":"#{VERSION}","archives":{"x":#{entry}}}).b)
    assert_nil GGen::Binary.saved_manifest(dir, VERSION)
  ensure
    FileUtils.rm_rf(dir)
  end

  def test_the_package_runs_the_server_of_this_tree_and_shares_its_major_and_minor
    cargo = File.read(File.join(Support::ROOT, "Cargo.toml"))
    assert_equal cargo[/^\[package\][^\[]*?^version = "([^"]+)"/m, 1], VERSION
    major, minor, patch = GGen::VERSION.split(".").map(&:to_i)
    server_major, server_minor, server_patch = VERSION.split(".").map(&:to_i)
    assert_equal [server_major, server_minor], [major, minor]
    assert_operator patch, :>=, server_patch
  end
end
