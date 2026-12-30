# frozen_string_literal: true

require "securerandom"
require_relative "ggen/version"
require_relative "ggen/error"
require_relative "ggen/zip"
require_relative "ggen/binary"
require_relative "ggen/resolver"
require_relative "ggen/outputs"
require_relative "ggen/kinds"
require_relative "ggen/job"
require_relative "ggen/session"
require_relative "ggen/server"

# Runs jobs in a `ggen session` child process. The process lives until `close`.
class GGen
  # How the Pod of a `runpod` session starts: `creating` the Pod, `starting` its container, or `waiting`
  # for its server. `elapsed_ms` is since the session started.
  Provision = Data.define(:name, :status, :elapsed_ms) do
    # @api private
    def self.from_json(message) = new(name: message[:name], status: message[:status], elapsed_ms: message[:elapsedMs])
  end

  # An instance a session started on a GPU cloud, as `ggen instances list` gives it. `provider` is `runpod`,
  # `id` the provider's ID of it, `name` the session's name, such as `runpod[:name]`, and `jobs` the queued and
  # running jobs, or nil when its server does not answer. `url` is the URL of its server, for opening a session
  # with `url`.
  Instance = Data.define(:provider, :id, :name, :gpu, :status, :created_at, :url, :jobs) do
    # @api private
    def self.from_json(instance)
      new(provider: instance[:provider], id: instance[:id], name: instance[:name], gpu: instance[:gpu],
          status: instance[:status], created_at: instance[:createdAt], url: instance[:url], jobs: instance[:jobs])
    end
  end

  # @api private
  module ForkHook
    def _fork
      GGen::Session.forking do
        pid = super
        GGen::Session.after_fork if pid.zero?
        pid
      end
    end
  end
  Process.singleton_class.prepend(ForkHook)

  class << self
    # Starts a session. With `url`, jobs are relayed to that `ggen serve` through the CPU binary,
    # Metal's on macOS arm64; with `runpod`, to one on a Runpod Pod it starts, the same way.
    # With a block, yields the session, closes it and returns the block's value.
    #
    # - `model_dir`: `--model-dir`, a path or an array of paths. Defaults to the binary's default.
    # - `binary_dir`: the binaries go to `<binary_dir>/<SERVER_VERSION>`. Defaults to `~/.cache/ggen/bin`.
    # - `prune_binaries`: `false` keeps the other versions' directories in `binary_dir` after downloading a binary.
    # - `backend`: `auto`, the default, runs the first of cuda, rocm, vulkan and cpu that
    #   `GGen.devices` lists; Metal on macOS arm64.
    # - `device`: the `index` of a device of the backend. Defaults to 0.
    # - `download`: `false` downloads neither the binary nor weights. With `url` or `runpod`, only the binary.
    # - `engine`: `fake` runs jobs without an engine or weights.
    # - `hf_token`: passed to the process, or the Pod, as `HF_TOKEN`.
    # - `civitai_token`: passed to the process, or the Pod, as `CIVITAI_TOKEN`.
    # - `url`, `api_key`: the `ggen serve` to relay jobs to, and its API key. With `runpod`, `api_key` is the
    #   `GGEN_API_KEY` of the Pod's server. Defaults to a new Pod's random key, or a reused Pod's own.
    # - `runpod`: a hash of
    #   - `gpu`: the GPU IDs, such as `NVIDIA A40`, tried in order until one can be placed.
    #   - `name`: `--runpod-name`: the Pod is `ggen-<name>`, and a session of the same name reuses it.
    #     Defaults to a random name.
    #   - `container_disk`: `--runpod-container-disk`: the GB of the Pod's container disk, which holds the weights.
    #     Defaults to 100.
    #   - `unused_timeout`: `--runpod-unused-timeout`: the seconds the Pod stays once no session or job uses it,
    #     at least 60. Defaults to 300. A reused Pod keeps the value it was created with.
    #   - `api_key`: defaults to the `RUNPOD_API_KEY` environment variable.
    # - `output_ttl`: the seconds a finished job and its unsaved outputs last. Defaults to 3600.
    # - `on_provision`: with `runpod`, called with a `GGen::Provision` until the Pod's server answers.
    # - `on_download`: called with a `GGen::DownloadProgress` while the binary downloads.
    def open(model_dir: nil, binary_dir: nil, prune_binaries: true, backend: nil, device: nil, download: true,
             engine: nil, hf_token: nil, civitai_token: nil, url: nil, api_key: nil, runpod: nil, on_provision: nil,
             output_ttl: nil, on_download: nil)
      mode = if !runpod.nil? then :runpod
             elsif !url.nil? then :url
             else :local
             end
      misplaced = case mode
                  when :runpod
                    { url: url, model_dir: model_dir, backend: backend, device: device, engine: engine }
                  when :url
                    { model_dir: model_dir, backend: backend, device: device, hf_token: hf_token,
                      civitai_token: civitai_token, engine: engine, on_provision: on_provision }
                  else { api_key: api_key, on_provision: on_provision }
                  end.compact.keys
      unless misplaced.empty?
        where = { local: "with url or runpod", url: "without url", runpod: "without runpod" }.fetch(mode)
        raise Error.new("INPUT_INVALID", "#{misplaced.join(', ')}: only #{where}", field: misplaced[0].to_s)
      end
      check_api_key(api_key)
      check_runpod(runpod) unless runpod.nil?

      resolved = Binary.resolve(binary_dir: binary_dir&.to_s, prune_binaries: prune_binaries,
                                backend: mode == :local ? backend : Binary.relay_backend, download: download,
                                on_download: on_download)
      args, env = case mode
                  when :runpod
                    runpod_arguments(runpod, api_key: api_key, hf_token: hf_token, civitai_token: civitai_token)
                  when :url
                    api_key_arguments(["--url", url.to_s], {}, api_key)
                  else
                    local_arguments(resolved.backend, download: download, model_dir: model_dir, device: device,
                                                      engine: engine, hf_token: hf_token, civitai_token: civitai_token)
                  end
      args << "--output-ttl=#{output_ttl}" unless output_ttl.nil?
      provision = on_provision && ->(message) { on_provision.call(Provision.from_json(message)) }
      ggen = new(Session.start(resolved.path, args, env, on_provision: provision,
                                                         kill_on_interrupt: mode != :runpod))
      return ggen unless block_given?

      begin
        yield ggen
      ensure
        ggen.close
      end
    end

    # Starts a `ggen serve` with the options of a local `open` and the binary they resolve.
    # With a block, yields the server, closes it and returns the block's value.
    #
    # - `host`: `--host`, an IP address. Defaults to `127.0.0.1`.
    # - `port`: `--port`. Defaults to 0, a free port.
    # - `api_key`: the bearer token every request must carry.
    def serve(model_dir: nil, binary_dir: nil, prune_binaries: true, backend: nil, device: nil, download: true,
              engine: nil, hf_token: nil, civitai_token: nil, host: nil, port: nil, api_key: nil, on_download: nil)
      check_api_key(api_key)
      resolved = Binary.resolve(binary_dir: binary_dir&.to_s, prune_binaries: prune_binaries, backend: backend,
                                download: download, on_download: on_download)
      args, env = local_arguments(resolved.backend, download: download, model_dir: model_dir, device: device,
                                                    engine: engine, hf_token: hf_token, civitai_token: civitai_token)
      args.push("--host", host.to_s) unless host.nil?
      args.push("--port", port.to_s) unless port.nil?
      args, env = api_key_arguments(args, env, api_key)
      server = Server.start(resolved.path, resolved.backend, args, env)
      return server unless block_given?

      begin
        yield server
      ensure
        server.close
      end
    end

    # The devices of the backends this machine can run, as `ggen devices`.
    def devices(binary_dir: nil, prune_binaries: true, download: true, on_download: nil)
      Binary.list_devices(binary_dir: binary_dir&.to_s, prune_binaries: prune_binaries, download: download,
                          on_download: on_download)
    end

    # The `GGen::Instance`s that sessions started on GPU clouds, as `ggen instances list`.
    # `runpod_api_key` defaults to the `RUNPOD_API_KEY` environment variable.
    def instances(runpod_api_key: nil, binary_dir: nil, prune_binaries: true, download: true, on_download: nil)
      instances_command(["list"], runpod_api_key: runpod_api_key, binary_dir: binary_dir,
                                  prune_binaries: prune_binaries, download: download, on_download: on_download)
    end

    # Stops the instances of `names`, every one when nil, that no session or job uses, or each of them with
    # `force`, as `ggen instances stop`, and returns the `GGen::Instance`s it stopped.
    def stop_instances(names = nil, force: false, runpod_api_key: nil, binary_dir: nil, prune_binaries: true,
                       download: true, on_download: nil)
      names = Array(names) # : Array[String]
      names.each { |name| check_name(name, "names") }
      args = force ? %w[stop --force] : %w[stop]
      instances_command([*args, "--", *names], runpod_api_key: runpod_api_key, binary_dir: binary_dir,
                                               prune_binaries: prune_binaries, download: download,
                                               on_download: on_download)
    end

    # Writes the binaries of `backends` for `platform` to `<binary_dir>/<SERVER_VERSION>` and the weights of
    # `models` to `model_dir`, with the CPU binary of this machine, Metal's on macOS arm64.
    # The block receives each kind with its `GGen::Progress`.
    #
    # - `models`: kinds, or `{ kind:, components: }` hashes, fetched in order as `fetch` does.
    # - `platform`: `linux-x86_64`, `linux-arm64`, `windows-x86_64` or `darwin-arm64`. Defaults to this machine's.
    # - `backends`, `binary_dir`: given together.
    # - `model_dir`: a path or an array of paths. Defaults to the binary's default.
    # - `hf_token`: passed to the process as `HF_TOKEN`.
    # - `civitai_token`: passed to the process as `CIVITAI_TOKEN`.
    # - `verify`: computes the SHA-256 of each weight already in `model_dir` instead of trusting its record.
    #
    # An exception raised in the block, or in the calling thread, stops the bundle.
    def bundle(models: nil, platform: nil, backends: nil, binary_dir: nil, model_dir: nil, hf_token: nil,
               civitai_token: nil, verify: false, &on_progress)
      bundle_with({ backend: Binary.relay_backend }, models: models, platform: platform, backends: backends,
                                                     binary_dir: binary_dir, model_dir: model_dir, hf_token: hf_token,
                                                     civitai_token: civitai_token, verify: verify, &on_progress)
    end

    # `bundle`, run by the binary `runner` resolves: its `binary_dir`, `backend`, `releases` and `engine`.
    # @api private
    def bundle_with(runner, models: nil, platform: nil, backends: nil, binary_dir: nil, model_dir: nil,
                    hf_token: nil, civitai_token: nil, verify: false, &on_progress)
      backends = (backends || []).map(&:to_s)
      if binary_dir.nil? != backends.empty?
        raise Error.new("INPUT_INVALID", "binary_dir, backends: only together",
                        field: binary_dir.nil? ? "binary_dir" : "backends")
      end

      unless binary_dir.nil?
        Binary.place_binaries(runner, platform: (platform || Binary.platform).to_s, backends: backends,
                                      binary_dir: binary_dir.to_s)
      end
      models = (models || []).map { |model| kind_and_components(model) }
      return nil if models.empty?

      GGen.open(binary_dir: runner[:binary_dir], backend: runner[:backend], engine: runner[:engine],
                model_dir: model_dir, hf_token: hf_token, civitai_token: civitai_token) do |ggen|
        any_kind = ggen # : untyped
        models.each do |kind, components|
          any_kind.fetch(kind, components: components, verify: verify) { |progress| on_progress&.call(kind, progress) }
        end
      end
      nil
    end

    private

    def kind_and_components(model)
      case model
      when String, Symbol then [model, nil]
      else [model[:kind], model[:components]]
      end
    end

    def local_arguments(backend, download:, model_dir:, device:, engine:, hf_token:, civitai_token:)
      args = [] # : Array[String]
      env = {} # : Hash[String, String]
      [model_dir].flatten.compact.each { |dir| args.push("--model-dir", dir.to_s) }
      args.push("--backend", backend)
      args.push("--device", device.to_s) unless device.nil?
      args.push("--engine", engine.to_s) unless engine.nil?
      args.push("--offline") if download == false
      env["HF_TOKEN"] = hf_token.to_s unless hf_token.nil?
      env["CIVITAI_TOKEN"] = civitai_token.to_s unless civitai_token.nil?
      [args, env]
    end

    def api_key_arguments(args, env, api_key)
      return [args, env] if api_key.nil?

      [args, env.merge("GGEN_API_KEY" => api_key.to_s)]
    end

    def check_api_key(api_key)
      raise Error.new("INPUT_INVALID", "api_key: empty", field: "api_key") if api_key == ""
    end

    def check_name(name, field)
      return if name.is_a?(String) && name.match?(/\A[a-z0-9-]{1,32}\z/)

      raise Error.new("INPUT_INVALID", "#{field}: expected 1 to 32 of a-z, 0-9 and -", field: field)
    end

    def check_runpod(runpod)
      raise Error.new("INPUT_INVALID", "runpod: expected a Hash", field: "runpod") unless runpod.is_a?(Hash)

      unknown = runpod.keys.find { |key| !%i[gpu name container_disk unused_timeout api_key].include?(key) }
      raise Error.new("INPUT_INVALID", "runpod.#{unknown}: unknown", field: "runpod.#{unknown}") unless unknown.nil?

      gpus = [runpod[:gpu]].flatten
      if gpus.empty? || gpus.any? { |gpu| !gpu.is_a?(String) || gpu.empty? }
        raise Error.new("INPUT_INVALID", "runpod.gpu: expected GPU IDs", field: "runpod.gpu")
      end

      check_name(runpod[:name], "runpod.name") unless runpod[:name].nil?
      { container_disk: 1, unused_timeout: 60 }.each do |key, least|
        value = runpod[key]
        next if value.nil? || (value.is_a?(Integer) && value >= least)

        raise Error.new("INPUT_INVALID", "runpod.#{key}: expected an integer of at least #{least}",
                        field: "runpod.#{key}")
      end
    end

    def runpod_arguments(runpod, api_key:, hf_token:, civitai_token:)
      args = ["--runpod-name=#{runpod[:name] || SecureRandom.hex(8)}"]
      [runpod[:gpu]].flatten.each { |gpu| args << "--runpod-gpu=#{gpu}" }
      args << "--runpod-container-disk=#{runpod[:container_disk]}" unless runpod[:container_disk].nil?
      args << "--runpod-unused-timeout=#{runpod[:unused_timeout]}" unless runpod[:unused_timeout].nil?
      env = { "RUNPOD_API_KEY" => runpod[:api_key], "GGEN_API_KEY" => api_key, "HF_TOKEN" => hf_token,
              "CIVITAI_TOKEN" => civitai_token }
      [args, env.compact.transform_values(&:to_s)]
    end

    def instances_command(args, runpod_api_key:, binary_dir:, prune_binaries:, download:, on_download:)
      resolved = Binary.resolve(binary_dir: binary_dir&.to_s, prune_binaries: prune_binaries,
                                backend: Binary.relay_backend, download: download, on_download: on_download)
      inherited = ENV.keys.select { |name| name.casecmp?("GGEN_API_KEY") }
      env = inherited.to_h { |name| [name, nil] } # : Hash[String, String?]
      env["RUNPOD_API_KEY"] = runpod_api_key.to_s unless runpod_api_key.nil?
      printed = begin
        JSON.parse(Binary.run(resolved.path, ["instances", *args], env), symbolize_names: true)
      rescue JSON::ParserError
        nil
      end
      raise Error.new("PROCESS_EXITED", "#{resolved.path} instances printed no instances") unless printed.is_a?(Array)

      printed.map { |instance| Instance.from_json(instance) }
    end
  end

  # The backend the session runs.
  attr_reader :backend

  # @api private
  def initialize(session)
    @session = session
    @moves = Moves.new
    @backend = session.backend
  end

  # Runs a job and waits for it; returns a `GGen::Result`. Takes the arguments of `submit`.
  def run(kind, **, &)
    @session.check_waiting
    wait(submit_any(kind, **, &))
  end

  # Submits a job and returns its `GGen::Job` at once. `inputs`, `formats` and `components`
  # take the keys of the request JSON; a media input is a file path. The block receives each
  # `GGen::Progress` and `on_log` each `GGen::LogRecord`, on the thread that reads the session.
  # `id` is the job ID, a random UUID by default.
  def submit(kind, **, &) = submit_any(kind, **, &)

  # `submit` with any kind.
  # @api private
  def submit_any(kind, inputs:, formats: nil, components: nil, id: nil, on_log: nil, &on_progress)
    kind = kind.to_s
    request = { kind: kind, inputs: media_refs(kind, inputs) } # : json_object
    request[:components] = components unless components.nil?
    request[:formats] = formats unless formats.nil?
    submit_request(request, id: id, on_progress: on_progress, on_log: on_log) do |done|
      outputs = done[:outputs].to_h { |output| [output[:name].to_sym, GGen.to_output(output, @moves)] }
      result_class(kind, done[:request]).new(outputs, done[:request]) # : untyped
    end
  end

  # Downloads the weights `kind` loads, the defaults with `components` in their place, without running the model,
  # and waits for it. `verify` computes the SHA-256 of each weight already in `model_dir` instead of trusting
  # its record.
  def fetch(kind, **, &)
    @session.check_waiting
    wait(submit_fetch_any(kind, **, &))
    nil
  end

  # Submits the job of `fetch` and returns its `GGen::Job` at once.
  def submit_fetch(kind, **, &) = submit_fetch_any(kind, **, &)

  # `submit_fetch` with any kind.
  # @api private
  def submit_fetch_any(kind, components: nil, verify: false, id: nil, on_log: nil, &on_progress)
    model = { kind: kind.to_s } # : json_object
    model[:components] = components unless components.nil?
    request = { kind: "fetch", model: model } # : json_object
    request[:verify] = true if verify
    submit_request(request, id: id, on_progress: on_progress, on_log: on_log) { nil }
  end

  # The backend, the device that runs jobs, the devices with their free memory, and the loaded model.
  def health = @session.health

  # The process ID of `ggen session`.
  def pid = @session.pid

  # Cancels unfinished jobs, removes unsaved outputs and ends the process.
  def close = @session.close

  def closed? = @session.closed?

  private

  def wait(job)
    job.result
  ensure
    job.cancel
  end

  def submit_request(request, id:, on_progress:, on_log:, &)
    id = SecureRandom.uuid if id.nil? || (id.is_a?(String) && id.empty?)
    @session.submit(id, request, on_progress: on_progress, on_log: on_log, &)
  end

  def result_class(kind, request)
    results = RESULTS[kind]
    return Result unless results

    formats = request.is_a?(Hash) ? request[:formats] : nil
    variant = if formats.is_a?(Hash)
                variants = { frames: :videoframes, images: :frames, image: :frame, audio: :audio, raster: :raster }
                variants.find { |key, _| formats.key?(key) }&.last
              end
    results.fetch(variant || :default) { results.fetch(:default) }
  end

  def media_refs(kind, inputs)
    return inputs unless inputs.is_a?(Hash)

    converted = inputs.dup
    MEDIA_INPUTS.fetch(kind, []).each do |key|
      [key.to_sym, key].each do |k|
        converted[k] = media_ref(converted[k]) if converted.key?(k)
      end
    end
    converted
  end

  def media_ref(value)
    case value
    when String then { path: value.empty? ? value : File.absolute_path(value) }
    when Array then value.map { |v| media_ref(v) }
    when Hash then media_hash(value)
    else
      value.respond_to?(:to_path) ? { path: File.absolute_path(value.to_path) } : value
    end
  end

  def media_hash(value)
    ref = value.dup
    path = value.key?(:path) ? :path : "path"
    ref[path] = File.absolute_path(ref[path]) if ref[path].is_a?(String) && !ref[path].empty?
    frames = value.key?(:frames) ? :frames : "frames"
    ref[frames] = media_ref(ref[frames]) if ref.key?(frames)
    audio = value.key?(:audio) ? :audio : "audio"
    ref[audio] = media_ref(ref[audio]) unless ref[audio].nil?
    ref
  end
end
