# frozen_string_literal: true

require "digest"
require "fileutils"
require "json"
require "net/http"
require "open3"
require "rbconfig"
require "securerandom"
require "tmpdir"
require "uri"

class GGen
  # A device of a backend, as `ggen devices` lists it. `memory_total` is in bytes.
  Device = Data.define(:backend, :index, :name, :memory_total)
  DownloadProgress = Data.define(:backend, :completed, :total)

  # @api private
  module Binary
    RELEASES = "https://github.com/shiwano/ggen/releases/download"
    MANIFEST = "manifest.json"
    ARCHIVE_DIGEST = ".archive-sha256"
    DOWNLOAD_INTERVAL = 0.25
    IDLE_TIMEOUT = 60
    ABANDONED = 60 * 60
    AUTO_ORDER = %w[cuda rocm vulkan cpu].freeze
    BACKENDS = %w[cpu cuda rocm vulkan metal].freeze
    REDIRECTS = 5
    VERSION_NAME = /\A\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.+-]+)?\z/

    Resolved = Data.define(:path, :backend)

    class ManifestError < StandardError; end
    class HTTPError < StandardError; end

    # What `on_download` raised, which ends the resolution as it is. No `rescue StandardError` catches it.
    class HandlerFailure < Exception # rubocop:disable Lint/InheritException
      attr_reader :thrown

      def initialize(thrown)
        super(thrown.message)
        @thrown = thrown
      end
    end

    module_function

    def platform
      os = case RbConfig::CONFIG["host_os"]
           when /linux/ then "linux"
           when /darwin/ then "darwin"
           when /mswin|mingw|cygwin/ then "windows"
           end
      arch = case RbConfig::CONFIG["host_cpu"]
             when /x86_64|x64|amd64/i then "x86_64"
             when /arm64|aarch64/i then "arm64"
             end
      unless os && arch
        raise Error.new("BINARY_UNAVAILABLE",
                        "unsupported platform #{RbConfig::CONFIG['host_os']}-#{RbConfig::CONFIG['host_cpu']}")
      end

      "#{os}-#{arch}"
    end

    def windows? = Gem.win_platform?

    # A relay runs no engine; the binary is the platform's lightest.
    def relay_backend = platform == "darwin-arm64" ? "metal" : "cpu"

    def default_binary_dir
      env = ->(name) { ENV[name].to_s.empty? ? nil : ENV.fetch(name) }
      env["GGEN_BINARY_DIR"] || File.join(env["XDG_CACHE_HOME"] || File.join(Dir.home, ".cache"), "ggen", "bin")
    end

    # Removes the directories of the other versions in `root`, ignoring a failure to remove one.
    def prune_versions(root, version)
      names = begin
        Dir.children(root)
      rescue SystemCallError
        [] # : Array[String]
      end
      names.each do |name|
        next if name == version || !name.valid_encoding? || !VERSION_NAME.match?(name)

        path = File.join(root, name)
        FileUtils.rm_rf(path) if File.directory?(path)
      end
    end

    # Removes the temporary directories of downloads to `binary_dir` that wrote nothing for an hour,
    # ignoring a failure.
    def remove_abandoned(binary_dir)
      Dir.glob(".#{platform}-*", base: binary_dir).each do |name|
        path = File.join(binary_dir, name)
        next unless File.lstat(path).directory?

        archive = File.join(path, "archive.zip")
        last = [path, archive].filter_map { |p| File.mtime(p) if File.exist?(p) }.max
        FileUtils.rm_rf(path) if last && Time.now - last > ABANDONED
      rescue SystemCallError
        next
      end
    end

    def executable(binary_dir, backend)
      File.join(binary_dir, "#{platform}-#{backend}", "bin", windows? ? "ggen.exe" : "ggen")
    end

    # Returns the `ggen` executable and its backend, downloading it unless `download` is false.
    def resolve(binary_dir: nil, prune_binaries: true, backend: nil, download: true, on_download: nil, releases: nil,
                idle_timeout: IDLE_TIMEOUT)
      handler_errors do
        Resolver.new(binary_dir: binary_dir, prune_binaries: prune_binaries, download: download,
                     on_download: on_download, releases: releases, idle_timeout: idle_timeout).resolve(backend)
      end
    end

    # `ggen devices`, run by the first binary in `binary_dir` that runs, the fallback's first,
    # else by `ggen-probe`, else, when the manifest has none for the platform,
    # by the downloaded fallback: Metal on macOS arm64, CPU elsewhere.
    def list_devices(binary_dir: nil, prune_binaries: true, download: true, on_download: nil, releases: nil)
      root = binary_dir || default_binary_dir
      dir = File.join(root, SERVER_VERSION)
      handler_errors { io_unavailable(dir) { find_devices(root, prune_binaries, download, on_download, releases) } }
    end

    # Raises what `on_download` raised in place of its `HandlerFailure`.
    def handler_errors
      yield
    rescue HandlerFailure => e
      raise e.thrown, cause: e.thrown.cause
    end

    # Turns a failure to read or write `binary_dir` into `BINARY_UNAVAILABLE`.
    def io_unavailable(binary_dir)
      yield
    rescue SystemCallError, IOError => e
      raise Error.new("BINARY_UNAVAILABLE", "#{binary_dir}: #{e.message}")
    end

    def find_devices(root, prune_binaries, download, on_download, releases)
      version = SERVER_VERSION
      binary_dir = File.join(root, version)
      releases ||= RELEASES
      download = download != false
      fallback = relay_backend
      installed = ([fallback] + (BACKENDS - [fallback])).select { |b| File.exist?(executable(binary_dir, b)) }
      errors = [] # : Array[StandardError]
      installed.each do |backend|
        resolved = resolve(binary_dir: root, backend: backend, download: false, releases: releases)
        return devices(resolved.path)
      rescue StandardError => e
        errors << e
      end
      tried = installed.dup
      source = begin
        saved_manifest(binary_dir, version)
      rescue StandardError
        nil
      end
      if source.nil? && download
        source = begin
          release_manifest(binary_dir, version, releases)
        rescue StandardError
          nil
        end
      end
      probe = source&.dig("probes", platform)
      if probe && (download || File.exist?(probe_path(binary_dir, probe)))
        tried << "ggen-probe"
        begin
          return probe_devices(ensure_probe(binary_dir, probe))
        rescue StandardError => e
          errors << e
        end
      end
      if !probe && download && !installed.include?(fallback)
        tried << fallback
        begin
          resolved = Resolver.new(binary_dir: root, prune_binaries: prune_binaries, download: true,
                                  on_download: on_download, releases: releases).resolve(fallback)
          return devices(resolved.path)
        rescue StandardError => e
          errors << e
        end
      end
      raise errors[0] if errors.size == 1

      if errors.empty?
        raise Error.new("BINARY_UNAVAILABLE",
                        "no ggen binary for #{platform} in #{binary_dir} and download is false")
      end

      last = errors[-1]
      message = tried.each_with_index.map { |name, i| "#{name}: #{errors[i].message}" }.join("; ")
      raise Error.new(last.is_a?(Error) ? last.code : "BINARY_UNAVAILABLE", message)
    end

    def parse_manifest(text, origin)
      manifest = JSON.parse(text)
      unless manifest.is_a?(Hash) && manifest["version"].is_a?(String) && manifest["archives"].is_a?(Hash) &&
             (manifest["probes"].nil? || manifest["probes"].is_a?(Hash))
        raise ManifestError, "#{origin}: not a manifest"
      end

      manifest["archives"].merge(manifest["probes"] || {}).each do |key, entry|
        next if entry.is_a?(Hash) && entry["sha256"].is_a?(String) && entry["url"].is_a?(String) &&
                entry["sha256"].match?(/\A[0-9a-f]{64}\z/i) && entry["size"].is_a?(Numeric) &&
                entry["size"].positive? && entry["url"].match?(%r{\Ahttps?://})

        raise ManifestError, "#{origin}: invalid entry #{key}"
      end
      manifest
    rescue JSON::ParserError, EncodingError, ArgumentError => e
      raise ManifestError, "#{origin}: #{e.message}"
    end

    def readable?(text)
      parse_manifest(text, MANIFEST)
      true
    rescue ManifestError
      false
    end

    def read_text(path)
      File.read(path, encoding: Encoding::UTF_8)
    rescue SystemCallError, IOError
      nil
    end

    # `<binary_dir>/manifest.json`, unless it is absent or unreadable; one of another version is refused.
    def saved_manifest(binary_dir, version)
      path = File.join(binary_dir, MANIFEST)
      text = read_text(path)
      return nil if text.nil? || !readable?(text)

      manifest = parse_manifest(text, path)
      if manifest["version"] != version
        raise Error.new("BINARY_UNAVAILABLE",
                        "#{binary_dir} holds the binaries of ggen #{manifest['version']}, not #{version}; " \
                        "use another binary_dir")
      end

      manifest
    end

    # The manifest of the release of `version`, saved as `<binary_dir>/manifest.json` when none is there.
    def release_manifest(binary_dir, version, releases)
      url = "#{releases}/v#{version}/#{MANIFEST}"
      text = nil
      manifest = nil
      begin
        text = http_get(url, &:read_body)
        manifest = parse_manifest(text, url)
        raise ManifestError, "version #{manifest['version']}, expected #{version}" if manifest["version"] != version
      rescue StandardError => e
        raise Error.new("BINARY_UNAVAILABLE", "#{url}: #{e.message}")
      end
      save(binary_dir, text)
      saved_manifest(binary_dir, version)
      manifest
    end

    # Writes `text` as `<binary_dir>/manifest.json` unless a readable one is there.
    def save(binary_dir, text)
      path = File.join(binary_dir, MANIFEST)
      current = read_text(path)
      return if current && readable?(current)

      FileUtils.mkdir_p(binary_dir)
      temp = File.join(binary_dir, ".#{MANIFEST}.#{SecureRandom.uuid}")
      File.binwrite(temp, text)
      File.rename(temp, path)
    end

    def check_version(binary, version)
      actual = run(binary, ["--version"]).strip.split(/\s+/).last
      return if actual == version

      raise Error.new("BINARY_UNAVAILABLE", "#{binary} is ggen #{actual}, not #{version}; use another binary_dir")
    end

    # `ggen bundle`, run by the binary `runner` resolves, with the release manifest of this version.
    def place_binaries(runner, platform:, backends:, binary_dir:)
      manifest = "#{runner[:releases] || RELEASES}/v#{SERVER_VERSION}/#{MANIFEST}"
      args = ["bundle", "--binary-dir", binary_dir, "--platform", platform]
      backends.each { |backend| args.push("--backend", backend) }
      args.push("--manifest", manifest)
      resolved = resolve(binary_dir: runner[:binary_dir], backend: runner[:backend], releases: runner[:releases])
      begin
        run(resolved.path, args)
      rescue Error => e
        stderr = e.stderr
        raise if stderr.nil?

        last = stderr.lines.map(&:strip).reject(&:empty?).last
        raise Error.new("BINARY_UNAVAILABLE", last ? last.delete_prefix("Error: ") : e.message, stderr: stderr)
      end
      nil
    end

    # Kills the process when the calling thread is interrupted.
    # Runs `binary` and gives its stdout, or raises the error it printed there.
    def run(binary, args, env = {})
      command = [binary, *args].join(" ")
      stdout, stderr, status = begin
        capture(binary, args, env)
      rescue SystemCallError => e
        raise Error.new("PROCESS_EXITED", "#{command}: #{e.message}")
      end
      return stdout if status.success?

      stderr = stderr[-8192..] || stderr
      printed = begin
        JSON.parse(stdout, symbolize_names: true)
      rescue JSON::ParserError
        nil
      end
      raise Error.from_detail(printed[:error], stderr: stderr) if printed.is_a?(Hash) && printed[:error].is_a?(Hash)

      raise Error.new("PROCESS_EXITED", "#{command} exited with #{status.exitstatus || status}", stderr: stderr)
    end

    def capture(binary, args, env = {})
      Open3.popen3(env, [binary, binary], *args) do |stdin, out, err, wait| # steep:ignore
        stdin.close
        readers = [out, err].map do |io|
          Thread.new do
            Thread.current.report_on_exception = false
            io.read
          end
        end
        begin
          [*readers.map(&:value), wait.value]
        ensure
          unless wait.join(0)
            begin
              Process.kill("KILL", wait.pid)
            rescue SystemCallError
              nil
            end
            wait.join
          end
        end
      end
    end

    def devices(binary) = parse_devices(run(binary, ["devices"]))

    def probe_devices(probe) = parse_devices(run(probe, []))

    def parse_devices(text)
      JSON.parse(text, symbolize_names: true).fetch(:devices).map do |d|
        Device.new(backend: d[:backend], index: d[:index], name: d[:name], memory_total: d[:memoryTotal])
      end
    rescue JSON::ParserError, KeyError, NoMethodError, TypeError => e
      raise Error.new("BINARY_UNAVAILABLE", "the device list is not valid: #{e.message}")
    end

    def probe_path(binary_dir, entry)
      name = entry["sha256"].downcase + (windows? ? ".exe" : "")
      File.join(binary_dir, "#{platform}-probe", name)
    end

    # Downloads `ggen-probe` unless it is there.
    def ensure_probe(binary_dir, entry)
      path = probe_path(binary_dir, entry)
      return path if File.exist?(path)

      dir = File.dirname(path)
      FileUtils.mkdir_p(dir)
      temp = File.join(dir, ".#{SecureRandom.uuid}")
      begin
        unavailable(entry) { fetch_archive(entry, temp) }
        File.chmod(0o755, temp) unless windows?
        begin
          File.rename(temp, path)
        rescue SystemCallError
          raise unless File.exist?(path)
        end
      ensure
        FileUtils.rm_f(temp)
      end
      path
    end

    def install(source, binary_dir, backend, on_download, idle_timeout: IDLE_TIMEOUT)
      key = "#{platform}-#{backend}"
      entry = source["archives"][key]
      unless entry
        raise Error.new("BINARY_UNAVAILABLE", "no archive for #{key} in the manifest of #{source['version']}")
      end

      dest = File.join(binary_dir, key)
      FileUtils.mkdir_p(binary_dir)
      temp = Dir.mktmpdir(".#{key}-", binary_dir)
      begin
        archive = File.join(temp, "archive.zip")
        unavailable(entry) do
          fetch_archive(entry, archive, idle_timeout: idle_timeout) do |completed|
            on_download&.call(DownloadProgress.new(backend: backend, completed: completed, total: entry["size"]))
          rescue StandardError => e
            raise HandlerFailure, e
          end
          Zip.extract(archive, File.join(temp, key))
        end
        unless File.exist?(executable(temp, backend))
          raise Error.new("BINARY_UNAVAILABLE", "#{entry['url']}: no ggen executable in the archive")
        end

        File.chmod(0o755, executable(temp, backend)) unless windows?
        File.write(File.join(temp, key, ARCHIVE_DIGEST), "#{entry['sha256']}\n")
        place(File.join(temp, key), dest, binary_dir, backend, entry)
      ensure
        FileUtils.rm_rf(temp)
      end
    end

    def place(extracted, dest, binary_dir, backend, entry)
      File.rename(extracted, dest)
    rescue SystemCallError => e
      unless File.exist?(executable(binary_dir, backend))
        raise Error.new("BINARY_UNAVAILABLE", "#{dest} exists without the ggen executable; remove it (#{e.message})")
      end

      recorded = read_text(File.join(dest, ARCHIVE_DIGEST)).to_s
      return if recorded.strip.downcase == entry["sha256"].downcase

      raise Error.new("BINARY_UNAVAILABLE", "#{dest} holds another archive than #{entry['url']}; remove it")
    end

    def unavailable(entry)
      yield
    rescue Error
      raise
    rescue StandardError => e
      raise Error.new("BINARY_UNAVAILABLE", "#{entry['url']}: #{e.message}")
    end

    def fetch_archive(entry, path, idle_timeout: IDLE_TIMEOUT)
      digest = Digest::SHA256.new
      completed = 0
      reported = -Float::INFINITY
      reported_bytes = 0
      File.open(path, "wb") do |file|
        http_get(entry["url"], idle_timeout: idle_timeout) do |response|
          response.read_body do |chunk|
            digest << chunk
            file.write(chunk)
            completed += chunk.bytesize
            now = Process.clock_gettime(Process::CLOCK_MONOTONIC)
            next unless now - reported >= DOWNLOAD_INTERVAL

            reported = now
            reported_bytes = completed
            yield completed if block_given?
          end
          yield completed if block_given? && reported_bytes != completed
        end
      end
      actual = digest.hexdigest
      return if actual == entry["sha256"].downcase

      raise Error.new("BINARY_UNAVAILABLE", "#{entry['url']}: SHA-256 #{actual} does not match #{entry['sha256']}")
    end

    # Yields the successful response of a GET, following redirects.
    def http_get(url, idle_timeout: IDLE_TIMEOUT)
      REDIRECTS.downto(0) do |left|
        uri = URI(url)
        location = nil
        result = nil
        Net::HTTP.start(uri.host.to_s, uri.port, use_ssl: uri.scheme == "https", open_timeout: 30,
                                                 read_timeout: idle_timeout, max_retries: 0) do |http|
          http.request(Net::HTTP::Get.new(uri)) do |response|
            redirect = response["location"]
            if response.is_a?(Net::HTTPRedirection) && redirect
              location = URI.join(url, redirect).to_s
            elsif !response.is_a?(Net::HTTPSuccess)
              raise HTTPError, "HTTP #{response.code}"
            else
              result = yield(response)
            end
          end
        end
        return result unless location
        raise HTTPError, "too many redirects" if left.zero?

        url = location
      end
    end
  end
end
