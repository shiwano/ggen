# frozen_string_literal: true

class GGen
  module Binary
    # Chooses the backend and makes its binary ready, for one call.
    # @api private
    class Resolver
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

      private

      def choose(backend)
        Binary.remove_abandoned(@binary_dir) if @download
        backend = backend&.to_s
        if backend.nil? || backend == "auto"
          chosen = begin
            detect(remote: false)
          rescue StandardError
            raise unless @download

            detect(remote: true)
          end
          if chosen[:missing]
            merged
            chosen = detect(remote: true)
          end
          backend = chosen[:backend]
        elsif !BACKENDS.include?(backend)
          raise Error.new("INPUT_INVALID", "backend: one of auto, #{BACKENDS.join(', ')}", field: "backend")
        end
        Resolved.new(path: ensure_backend(backend), backend: backend)
      end

      def known = Binary.saved_manifest(@binary_dir, @version)

      def merged
        @merged ||= begin
          release = Binary.release_manifest(@binary_dir, @version, @releases)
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

      def installed
        names = begin
          Dir.children(@binary_dir)
        rescue SystemCallError
          [] # : Array[String]
        end
        names.filter_map { |name| name.delete_prefix("#{@platform}-") if name.start_with?("#{@platform}-") }
             .select { |b| BACKENDS.include?(b) && File.exist?(Binary.executable(@binary_dir, b)) }
      end

      def detect(remote:)
        return { backend: "metal" } if @platform == "darwin-arm64"

        installed = self.installed
        source = nil
        unreachable = ""
        consulted = false
        if @download
          local = known
          if !remote && local
            source = local
          elsif remote || AUTO_ORDER.none? { |b| installed.include?(b) }
            consulted = true
            begin
              source = merged
            rescue StandardError => e
              unreachable = " (#{e.message})"
            end
          end
        end
        archives = source ? source["archives"] : {} # : Hash[String, untyped]
        candidates = AUTO_ORDER.select { |b| installed.include?(b) || archives.key?("#{@platform}-#{b}") }
        if candidates.empty?
          where = @download ? "#{@binary_dir} or the manifest of #{@version}" : @binary_dir
          raise Error.new("BINARY_UNAVAILABLE", "no ggen binary for #{@platform} in #{where}#{unreachable}")
        end
        return { backend: "cpu" } if (consulted || !@download) && candidates == ["cpu"]

        order = candidates.select { |b| b == "cpu" } +
                candidates.select { |b| b != "cpu" && installed.include?(b) } +
                candidates.select { |b| b != "cpu" && !installed.include?(b) }
        probe = source&.dig("probes", @platform)
        listers = order.select { |b| !probe || installed.include?(b) }.map do |b|
          [b, -> { Binary.devices(ensure_backend(b)) }] # : [String, ^() -> Array[Device]]
        end
        if probe && !(order - installed).empty?
          listers << ["ggen-probe", -> { Binary.probe_devices(Binary.ensure_probe(@binary_dir, probe)) }]
        end
        failures = [] # : Array[String]
        listers.each do |name, list|
          available = begin
            list.call.map(&:backend)
          rescue StandardError => e
            failures << "#{name}: #{e.message}"
            next
          end
          usable = candidates.select { |b| available.include?(b) }
          unless usable.empty?
            better = AUTO_ORDER.take(AUTO_ORDER.index(usable[0]) || 0)
            missing = @download && !consulted && better.any? do |b|
              available.include?(b) && !installed.include?(b) && !archives.key?("#{@platform}-#{b}")
            end
            return { backend: usable[0], missing: missing }
          end
          failures << "#{name}: none of #{candidates.join(', ')} has a device"
          break
        end
        raise Error.new("BINARY_UNAVAILABLE", "no ggen backend for #{@platform} runs here (#{failures.join('; ')})")
      end
    end
  end
end
