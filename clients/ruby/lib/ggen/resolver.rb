# frozen_string_literal: true

class GGen
  module Binary
    # One resolution of the binary, or of the devices.
    # @api private
    class Resolver
      # A program that lists the devices.
      Lister = Data.define(:name, :list)
      # The manifest `auto` chooses with: whether the release's was asked for, and why it is missing.
      Source = Data.define(:manifest, :consulted, :unreachable)

      def initialize(binary_dir:, prune_binaries:, download:, on_download:, releases:,
                     idle_timeout: IDLE_TIMEOUT)
        @version = SERVER_VERSION
        @root = binary_dir || Binary.default_binary_dir
        @binary_dir = File.join(@root, @version)
        @prune_binaries = prune_binaries != false
        @download = download != false
        @on_download = on_download
        @releases = releases || RELEASES
        @platform = Binary.platform
        @idle_timeout = idle_timeout
      end

      def resolve(backend)
        Binary.io_unavailable(@binary_dir) { choose(backend) }
      end

      def find_devices
        Binary.io_unavailable(@binary_dir) do
          fallback = Binary.relay_backend
          installed = installed([fallback] | BACKENDS)
          failures = [] # : Array[[String, StandardError]]
          _, devices = first_devices(installed.map { |b| resolved_lister(b, download: false) }, failures) ||
                       first_devices(downloaded_listers(fallback, installed), failures)
          devices || raise(listing_error(failures))
        end
      end

      private

      def choose(backend)
        Binary.remove_abandoned(@binary_dir) if @download
        backend = backend&.to_s
        if backend.nil? || backend == "auto"
          backend = auto
        elsif !BACKENDS.include?(backend)
          raise Error.new("INPUT_INVALID", "backend: one of auto, #{BACKENDS.join(', ')}", field: "backend")
        end
        Resolved.new(path: ensure_backend(backend), backend: backend)
      end

      def auto
        return "metal" if @platform == "darwin-arm64"

        backend, missing = begin
          detect(remote: false)
        rescue StandardError
          raise unless @download

          detect(remote: true)
        end
        return backend unless missing

        merged
        detect(remote: true).first
      end

      # The error of `find_devices` when nothing lists the devices.
      def listing_error(failures)
        return failures[0][1] if failures.size == 1

        last = failures.last&.last
        if last.nil?
          return Error.new("BINARY_UNAVAILABLE",
                           "no ggen binary for #{@platform} in #{@binary_dir} and download is false")
        end
        Error.new(last.is_a?(Error) ? last.code : "BINARY_UNAVAILABLE", describe(failures))
      end

      # What lists the devices when no installed binary does.
      def downloaded_listers(fallback, installed)
        source = quietly { known } || (quietly { fetched } if @download)
        probe = source&.dig("probes", @platform)
        if probe
          usable = @download || File.exist?(Binary.probe_path(@binary_dir, probe))
          return usable ? [probe_lister(probe)] : []
        end
        return [] if !@download || installed.include?(fallback)

        [resolved_lister(fallback, download: true)]
      end

      def quietly
        yield
      rescue StandardError
        nil
      end

      # The name of the first of `listers` that runs and its devices; `failures` gets those before it.
      def first_devices(listers, failures)
        listers.each do |lister|
          return [lister.name, lister.list.call]
        rescue StandardError => e
          failures << [lister.name, e]
        end
        nil
      end

      def describe(failures) = failures.map { |name, error| "#{name}: #{error.message}" }.join("; ")

      def fetched = Binary.release_manifest(@binary_dir, @version, @releases)

      def known = Binary.saved_manifest(@binary_dir, @version)

      def merged
        @merged ||= begin
          release = fetched
          saved = known
          {
            "version" => @version,
            "archives" => release["archives"].merge(saved&.fetch("archives") || {}),
            "probes" => (release["probes"] || {}).merge(saved&.fetch("probes", nil) || {})
          }
        end
      end

      def ensure_backend(backend)
        path = Binary.executable(@binary_dir, backend)
        key = "#{@platform}-#{backend}"
        if File.exist?(path)
          expected = known&.dig("archives", key, "sha256")
          recorded = Binary.read_text(File.join(@binary_dir, key, ARCHIVE_DIGEST))
          if !expected || !recorded
            Binary.check_version(path, @version)
          elsif recorded.strip.downcase != expected.downcase
            raise Error.new("BINARY_UNAVAILABLE",
                            "#{File.join(@binary_dir, key)} holds another archive than the manifest of " \
                            "#{@version}; remove it")
          end
          return path
        end
        raise Error.new("BINARY_UNAVAILABLE", "#{path} not found and download is false") unless @download

        local = known
        source = local && local["archives"].key?(key) ? local : merged
        Binary.install(source, @binary_dir, backend, @on_download, idle_timeout: @idle_timeout)
        Binary.prune_versions(@root, @version) if @prune_binaries
        path
      end

      # Those of `backends` whose executable is in the binary directory.
      def installed(backends) = backends.select { |b| File.exist?(Binary.executable(@binary_dir, b)) }

      # The first backend of `AUTO_ORDER` with a binary whose devices are here, and whether the devices report
      # a better one that only the release's manifest may have; `remote` asks the release first.
      def detect(remote:)
        installed = installed(AUTO_ORDER)
        source = source(remote, installed)
        candidates = candidates(source, installed)
        settled = source.consulted || !@download
        return ["cpu", false] if settled && candidates == ["cpu"]

        failures = [] # : Array[[String, StandardError]]
        name, devices = first_devices(listers(candidates, installed, source.manifest), failures)
        if name && devices
          available = AUTO_ORDER & devices.map(&:backend)
          backend = (available & candidates).first
          return [backend, !settled && backend != available.first] if backend

          failures << [name, StandardError.new("none of #{candidates.join(', ')} has a device")]
        end
        raise Error.new("BINARY_UNAVAILABLE", "no ggen backend for #{@platform} runs here (#{describe(failures)})")
      end

      def source(remote, installed)
        return Source.new(manifest: nil, consulted: false, unreachable: nil) unless @download

        manifest = known
        if !remote && (manifest || !installed.empty?)
          return Source.new(manifest: manifest, consulted: false, unreachable: nil)
        end

        begin
          Source.new(manifest: merged, consulted: true, unreachable: nil)
        rescue StandardError => e
          Source.new(manifest: nil, consulted: true, unreachable: e)
        end
      end

      # The backends that are installed or have an archive, in the order of `AUTO_ORDER`.
      def candidates(source, installed)
        archives = source.manifest&.fetch("archives") || {} # : Hash[String, untyped]
        candidates = AUTO_ORDER.select { |b| installed.include?(b) || archives.key?("#{@platform}-#{b}") }
        return candidates unless candidates.empty?

        where = @download ? "#{@binary_dir} or the manifest of #{@version}" : @binary_dir
        why = source.unreachable && " (#{source.unreachable.message})"
        raise Error.new("BINARY_UNAVAILABLE", "no ggen binary for #{@platform} in #{where}#{why}")
      end

      # The candidates' binaries, cpu's first, then the installed ones; `ggen-probe` stands in for those not
      # installed.
      def listers(candidates, installed, manifest)
        order = (["cpu"] & candidates) | (candidates & installed) | candidates
        probe = manifest&.dig("probes", @platform)
        own = probe ? order & installed : order
        listers = own.map { |b| Lister.new(name: b, list: -> { Binary.devices(ensure_backend(b)) }) }
        listers << probe_lister(probe) if own.size < order.size
        listers
      end

      def resolved_lister(backend, download:)
        resolver = Resolver.new(binary_dir: @root, prune_binaries: @prune_binaries, download: download,
                                on_download: @on_download, releases: @releases, idle_timeout: @idle_timeout)
        Lister.new(name: backend, list: -> { Binary.devices(resolver.resolve(backend).path) })
      end

      def probe_lister(probe)
        Lister.new(name: "ggen-probe", list: -> { Binary.probe_devices(Binary.ensure_probe(@binary_dir, probe)) })
      end
    end
  end
end
