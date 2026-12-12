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
    # Metal's on macOS arm64. With a block, yields the session, closes it and returns the block's value.
    #
    # - `model_dir`: `--model-dir`, a path or an array of paths. Defaults to the binary's default.
    # - `binary_dir`: the binaries go to `<binary_dir>/<SERVER_VERSION>`. Defaults to `~/.cache/ggen/bin`.
    # - `prune_binaries`: `false` keeps the other versions' directories in `binary_dir` after downloading a binary.
    # - `backend`: `auto`, the default, runs the first of cuda, rocm, vulkan and cpu that
    #   `GGen.devices` lists; Metal on macOS arm64.
    # - `device`: the `index` of a device of the backend. Defaults to 0.
    # - `download`: `false` downloads neither the binary nor weights. With `url`, only the binary.
    # - `engine`: `fake` runs jobs without an engine or weights.
    # - `hf_token`: passed to the process as `HF_TOKEN`.
    # - `civitai_token`: passed to the process as `CIVITAI_TOKEN`.
    # - `url`, `api_key`: the `ggen serve` to relay jobs to, and its API key.
    # - `on_download`: called with a `GGen::DownloadProgress` while the binary downloads.
    def open(model_dir: nil, binary_dir: nil, prune_binaries: true, backend: nil, device: nil, download: true,
             engine: nil, hf_token: nil, civitai_token: nil, url: nil, api_key: nil, on_download: nil)
      relay = !url.nil?
      misplaced = if relay
                    { model_dir: model_dir, backend: backend, device: device, hf_token: hf_token,
                      civitai_token: civitai_token, engine: engine }.compact.keys
                  else
                    api_key.nil? ? [] : [:api_key] # : Array[Symbol]
                  end
      unless misplaced.empty?
        raise Error.new("INPUT_INVALID", "#{misplaced.join(', ')}: only #{relay ? 'without' : 'with'} url",
                        field: misplaced[0].to_s)
      end

      resolved = Binary.resolve(binary_dir: binary_dir&.to_s, prune_binaries: prune_binaries,
                                backend: relay ? Binary.relay_backend : backend, download: download,
                                on_download: on_download)
      args, env = if relay
                    api_key_arguments(["--url", url.to_s], {}, api_key)
                  else
                    local_arguments(resolved.backend, download: download, model_dir: model_dir, device: device,
                                                      engine: engine, hf_token: hf_token, civitai_token: civitai_token)
                  end
      ggen = new(Session.start(resolved.path, args, env))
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

    # Writes the binaries of `backends` for `platform` to `<binary_dir>/<SERVER_VERSION>` and the weights of
    # `models` to `model_dir`, with the CPU binary of this machine, Metal's on macOS arm64.
    # The block receives each kind with its `GGen::Progress`.
    #
    # - `models`: kinds, or `{ kind:, components: }` hashes, fetched in order as `fetch` does.
    # - `platform`: `linux-x86_64`, `windows-x86_64` or `darwin-arm64`. Defaults to this machine's.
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
  def generate(kind, **, &)
    @session.check_waiting
    submit_any(kind, **, &).result
  end

  # Submits a job and returns its `GGen::Job` at once. `inputs`, `params`, `formats` and `components`
  # take the keys of the request JSON; a media input is a file path. The block receives each
  # `GGen::Progress` and `on_log` each `GGen::LogRecord`, on the thread that reads the session.
  # `id` is the job ID, a random UUID by default.
  def submit(kind, **, &) = submit_any(kind, **, &)

  # `submit` with any kind.
  # @api private
  def submit_any(kind, inputs:, params: {}, formats: nil, components: nil, id: nil, on_log: nil, &on_progress)
    kind = kind.to_s
    request = { kind: kind, inputs: media_refs(kind, inputs), params: params || {} } # : json_object
    request[:components] = components unless components.nil?
    request[:formats] = formats unless formats.nil?
    run(request, id: id, on_progress: on_progress, on_log: on_log) do |done|
      outputs = done[:outputs].to_h { |output| [output[:name].to_sym, GGen.to_output(output, @moves)] }
      result_class(kind, done[:request]).new(outputs, done[:request]) # : untyped
    end
  end

  # Downloads the weights `kind` loads, the defaults with `components` in their place, without generating,
  # and waits for it. `verify` computes the SHA-256 of each weight already in `model_dir` instead of trusting
  # its record.
  def fetch(kind, **, &)
    @session.check_waiting
    submit_fetch_any(kind, **, &).result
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
    run(request, id: id, on_progress: on_progress, on_log: on_log) { nil }
  end

  # The backend, the device that runs jobs, the devices with their free memory, and the loaded model.
  def health = @session.health

  # The process ID of `ggen session`.
  def pid = @session.pid

  # Cancels unfinished jobs, removes unsaved outputs and ends the process.
  def close = @session.close

  def closed? = @session.closed?

  private

  def run(request, id:, on_progress:, on_log:, &)
    @session.submit(id.nil? ? SecureRandom.uuid : id, request, on_progress: on_progress, on_log: on_log, &)
  end

  def result_class(kind, request)
    results = RESULTS[kind]
    return Result unless results

    formats = request.is_a?(Hash) ? request[:formats] : nil
    variant = if formats.is_a?(Hash)
                { images: :frames, image: :frame, audio: :audio }.find { |key, _| formats.key?(key) }&.last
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
    when String then { path: value }
    when Array then value.map { |v| media_ref(v) }
    when Hash
      frames = value.key?(:frames) ? :frames : "frames"
      return value unless value.key?(frames)

      video = value.dup
      video[frames] = media_ref(video[frames])
      audio = value.key?(:audio) ? :audio : "audio"
      video[audio] = media_ref(video[audio]) unless video[audio].nil?
      video
    else
      value.respond_to?(:to_path) ? { path: value.to_path } : value
    end
  end
end
