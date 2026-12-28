# frozen_string_literal: true

require_relative "test_helper"
require "socket"
require "timeout"

class GGenTest < Minitest::Test
  IMAGE = { prompt: "A white ceramic teapot.", width: 256, height: 256 }.freeze
  RAIN = { prompt: "Rain." }.freeze

  def setup
    @bin = Support.binary_dir
    @models = Support.temp("models")
    @out = Support.temp("out")
  end

  def teardown
    [@bin, @models, @out].each { |dir| FileUtils.rm_rf(dir) }
  end

  def options = { binary_dir: @bin, model_dir: @models, backend: "cpu", engine: "fake" }

  def start(**extra, &) = GGen.open(**options, **extra, &)

  def skip_without_fork = Process.respond_to?(:fork) || skip("fork is not available")

  def test_outputs_can_be_read_streamed_and_saved_and_unsaved_ones_go_at_close
    ggen = start
    first = ggen.run("krea2/image.generate", inputs: IMAGE, params: { seed: 1 }, id: "kept")
    second = ggen.run("krea2/image.generate", inputs: IMAGE, params: { seed: 2 })
    bytes = first[:image].read
    assert_equal first[:image].size, bytes.bytesize
    assert_equal Encoding::BINARY, bytes.encoding
    assert_equal bytes, first[:image].open(&:read)
    saved = File.join(@out, "nested", "teapot.png")
    assert_equal saved, first[:image].save(saved)
    assert_equal saved, first[:image].file
    assert_equal bytes, File.binread(saved)
    again = ggen.run("krea2/image.generate", inputs: IMAGE, params: { seed: 1 }, id: "kept")
    assert_equal saved, again[:image].file
    assert_equal bytes, again[:image].read
    moved = File.join(@out, "moved.png")
    again[:image].save(moved)
    assert_equal moved, first[:image].file
    other = ggen.run("krea2/image.generate", inputs: IMAGE, params: { seed: 3 })
    overwritten = File.join(@out, "overwritten.png")
    other[:image].save(overwritten)
    first[:image].save(overwritten)
    assert_raises(IOError) { other[:image].file }
    third = ggen.run("krea2/image.generate", inputs: IMAGE, params: { seed: 4 })
    linked = File.join(@out, "linked")
    File.symlink(@out, linked)
    third[:image].save(File.join(linked, "overwritten.png"))
    assert_raises(IOError) { first[:image].file }
    unsaved = second[:image].file
    ggen.close
    assert_equal third[:image].size, File.size(overwritten)
    refute File.exist?(unsaved)
  end

  def test_a_job_and_its_unsaved_outputs_go_after_output_ttl
    start(output_ttl: 2) do |ggen|
      run = ->(id) { ggen.run("krea2/image.generate", inputs: IMAGE, id: id)[:image] }
      kept = run.call("kept")
      saved = File.join(@out, "teapot.png")
      kept.save(saved)
      unsaved = run.call("unsaved").file
      Timeout.timeout(30) { sleep 0.05 while File.exist?(unsaved) }
      assert_equal saved, kept.file
      assert_equal kept.size, File.size(saved)
      refute_equal saved, run.call("kept").file
    end
  end

  def test_jobs_run_concurrently_and_report_status_and_progress
    start do |ggen|
      seen = []
      image = ggen.submit("krea2/image.generate", inputs: IMAGE, params: { steps: 40 }) { |p| seen << p }
      voice = File.join(Support::MEDIA, "voice.wav")
      speech = ggen.submit("qwen3_tts/audio.speech", inputs: { prompt: "Hello.", references: [{ audio: voice }] })
      assert_equal 256, image.result[:image].width
      assert_equal 1, speech.result[:audio].channels
      assert_equal "queued", seen[0].status
      assert(seen.any? { |p| p.status == "running" && p.fraction.is_a?(Numeric) })
    end
  end

  def test_run_from_threads
    start do |ggen|
      threads = Array.new(3) do |i|
        Thread.new { ggen.run("krea2/image.generate", inputs: IMAGE, params: { seed: i }) }
      end
      results = threads.map(&:value)
      assert_equal([256] * 3, results.map { |r| r[:image].width })
    end
  end

  def test_a_cancelled_job_raises_cancelled
    start do |ggen|
      job = nil
      job = ggen.submit("stable_audio/audio.generate", inputs: RAIN, params: { steps: 1000 }) do |p|
        job&.cancel if p.fraction
      end
      assert_equal "CANCELLED", assert_raises(GGen::Error) { job.result }.code
      job.cancel
      assert ggen.run("krea2/image.generate", inputs: IMAGE)[:image]
    end
  end

  def test_a_job_cancelled_from_a_signal_handler
    start do |ggen|
      job = ggen.submit("stable_audio/audio.generate", inputs: RAIN, params: { steps: 1000 })
      previous = Signal.trap("USR1") { job.cancel }
      begin
        Process.kill("USR1", Process.pid)
        assert_equal "CANCELLED", assert_raises(GGen::Error) { job.result }.code
      ensure
        Signal.trap("USR1", previous)
      end
    end
  end

  def test_a_timeout_while_running_cancels_the_job
    start do |ggen|
      run_job = lambda do
        ggen.run("stable_audio/audio.generate", inputs: RAIN, params: { steps: 1000 }, id: "interrupted")
      end
      assert_raises(Timeout::Error) { Timeout.timeout(0.5) { run_job.call } }
      deadline = Process.clock_gettime(Process::CLOCK_MONOTONIC) + 10
      error = loop do
        resubmitted = assert_raises(GGen::Error) { run_job.call }
        break resubmitted unless resubmitted.code == "JOB_CONFLICT"

        assert_operator Process.clock_gettime(Process::CLOCK_MONOTONIC), :<, deadline
        sleep 0.05
      end
      assert_equal "CANCELLED", error.code
    end
  end

  def test_a_cancel_reaches_only_the_job_it_was_for
    session = GGen::Session.allocate
    stdin = StringIO.new
    ended, resubmitted = Array.new(2) { GGen::Job.new("same", session, on_progress: nil, on_log: nil) { nil } }
    { lock: Mutex.new, stdin: stdin, outbox: Queue.new, pending: { "same" => resubmitted } }.each do |name, value|
      session.instance_variable_set(:"@#{name}", value)
    end
    session.cancel(ended)
    session.cancel(resubmitted)
    session.instance_variable_get(:@outbox) << :close
    session.send(:write_lines)
    assert_equal %({"type":"cancel","id":"same"}\n), stdin.string
  end

  def test_close_cancels_running_jobs
    ggen = start
    job = ggen.submit("stable_audio/audio.generate", inputs: RAIN, params: { steps: 1000 })
    sleep 0.1
    ggen.close
    assert_equal "CANCELLED", assert_raises(GGen::Error) { job.result }.code
    assert ggen.closed?
    ggen.close
  end

  def test_a_process_that_died_fails_jobs_with_process_exited_and_its_stderr
    start do |ggen|
      job = ggen.submit("stable_audio/audio.generate", inputs: RAIN, params: { steps: 1000 })
      sleep 0.1
      Process.kill("KILL", ggen.pid)
      running = assert_raises(GGen::Error) { job.result }
      after = assert_raises(GGen::Error) { ggen.run("krea2/image.generate", inputs: IMAGE) }
      [running, after].each do |error|
        assert_equal "PROCESS_EXITED", error.code
        assert_kind_of String, error.stderr
      end
    end
  end

  def test_a_job_id_resubmitted_while_running_is_a_conflict
    start do |ggen|
      first = ggen.submit("krea2/image.generate", inputs: IMAGE, params: { steps: 10 }, id: "same")
      error = assert_raises(GGen::Error) { ggen.submit("krea2/image.generate", inputs: IMAGE, id: "same") }
      assert_equal "JOB_CONFLICT", error.code
      assert first.result[:image]
    end
  end

  def test_a_job_id_in_another_encoding_is_sent_and_matched_as_utf8
    start do |ggen|
      id = +"utf16"
      job = ggen.submit("krea2/image.generate", inputs: IMAGE, id: id.encode(Encoding::UTF_16LE))
      assert_equal "utf16", job.id
      assert_equal Encoding::UTF_8, job.id.encoding
      assert job.result[:image]
      error = assert_raises(GGen::Error) { ggen.submit("krea2/image.generate", inputs: IMAGE, id: "\xff".b) }
      assert_equal %w[INPUT_INVALID id], [error.code, error.field]
    end
  end

  def test_a_request_that_is_not_json_is_input_invalid
    start do |ggen|
      [{ prompt: "\xff".b.force_encoding(Encoding::UTF_8) }, { prompt: "x", width: Float::NAN }].each do |inputs|
        error = assert_raises(GGen::Error) { ggen.submit("krea2/image.generate", inputs: inputs) }
        assert_equal "INPUT_INVALID", error.code
      end
      assert ggen.run("krea2/image.generate", inputs: IMAGE)[:image]
    end
  end

  def test_a_result_is_the_class_of_its_kind_and_formats
    start do |ggen|
      assert_instance_of GGen::Kinds::Krea2ImageGenerate, ggen.run("krea2/image.generate", inputs: IMAGE)
      video = { prompt: "Steam.", width: 64, height: 64 }
      params = { length: 9 }
      frames = ggen.run("ltx2/video.generate", inputs: video, params: params, formats: { images: "png" })
      assert_instance_of GGen::Kinds::Ltx2VideoGenerateFrames, frames
      assert_equal %i[frames], frames.map(&:first)
      beside = ggen.run("ltx2/video.generate", inputs: video, params: params, formats: { frames: [0, -1] })
      assert_instance_of GGen::Kinds::Ltx2VideoGenerateVideoFrames, beside
      assert_equal 2, beside[:frames].items.size
      assert_equal 9, beside[:video].count
      frame = ggen.run("ltx2/video.generate", inputs: video, params: params, formats: { image: "png", frame: 3 })
      assert_instance_of GGen::Kinds::Ltx2VideoGenerateFrame, frame
      assert_equal "image/png", frame[:image].media_type
      assert_nil frame[:frames]
      audio = ggen.run("ltx2/video.generate", inputs: video, params: params, formats: { audio: "wav" })
      assert_instance_of GGen::Kinds::Ltx2VideoGenerateAudio, audio
      assert_equal "audio/wav", audio[:audio].media_type
      assert_nil audio[:video]
      omitted = ggen.run("ltx2/video.generate", inputs: video, params: params)
      assert_instance_of GGen::Kinds::Ltx2VideoGenerate, omitted
      assert omitted[:video]
    end
  end

  def test_events_are_read_as_utf8_lines_whatever_the_io_settings
    internal = Encoding.default_internal
    separator = $/ # rubocop:disable Style/SpecialGlobalVars
    begin
      Warning[:deprecated] = false
      Encoding.default_internal = Encoding::US_ASCII
      $/ = nil
      start do |ggen|
        result = ggen.run("krea2/image.generate", inputs: IMAGE.merge(prompt: "白いティーポット"))
        assert_equal "白いティーポット", result.request.dig(:inputs, :prompt)
      end
    ensure
      $/ = separator
      Encoding.default_internal = internal
    end
  end

  def test_waiting_in_a_progress_block_is_refused_before_submitting
    start do |ggen|
      nested = nil
      job = ggen.submit("krea2/image.generate", inputs: IMAGE) do |p|
        next unless p.status == "running" && nested.nil?

        nested = begin
          ggen.run("krea2/image.generate", inputs: IMAGE, id: "nested")
        rescue ThreadError => e
          e
        end
      end
      job.result
      assert_kind_of ThreadError, nested
      assert ggen.run("krea2/image.generate", inputs: IMAGE, id: "nested")[:image]
    end
  end

  def test_a_job_id_that_is_not_a_string_is_refused_before_sending
    start do |ggen|
      error = assert_raises(GGen::Error) { ggen.submit("krea2/image.generate", inputs: IMAGE, id: 1) }
      assert_equal %w[INPUT_INVALID id], [error.code, error.field]
    end
  end

  def test_a_progress_block_that_raises_fails_only_its_own_job
    start do |ggen|
      raised = Class.new(StandardError)
      job = ggen.submit("stable_audio/audio.generate", inputs: RAIN, params: { steps: 1000 }) do |p|
        raise raised, "block" if p.fraction
      end
      assert_raises(raised) { job.result }
      waiting = ggen.submit("krea2/image.generate", inputs: IMAGE) do |p|
        ggen.health if p.status == "running"
      end
      assert_raises(ThreadError) { waiting.result }
      assert ggen.run("krea2/image.generate", inputs: IMAGE)[:image]
    end
  end

  def test_a_request_over_the_session_line_limit_is_refused_before_sending
    start do |ggen|
      error = assert_raises(GGen::Error) do
        ggen.run("krea2/image.generate", inputs: IMAGE.merge(prompt: "a" * (17 << 20)))
      end
      assert_equal "PAYLOAD_TOO_LARGE", error.code
      assert ggen.run("krea2/image.generate", inputs: IMAGE)[:image]
    end
  end

  def test_inputs_take_string_keys_and_pathnames
    require "pathname"
    start do |ggen|
      voice = Pathname(Support::MEDIA) / "voice.wav"
      result = ggen.run(:"qwen3_tts/audio.speech",
                        inputs: { "prompt" => "Hello.", "references" => [{ "audio" => voice }] })
      assert_equal 1, result[:audio].channels
      assert_equal "qwen3_tts/audio.speech", result.request[:kind]
    end
  end

  def test_a_result_matches_a_hash_pattern_of_its_outputs
    start do |ggen|
      ggen.run("krea2/image.generate", inputs: IMAGE) => { image: }
      assert_equal 256, image.width
      assert_raises(NoMatchingPatternKeyError) { ggen.run("krea2/image.generate", inputs: IMAGE) => { audio: } }
    end
  end

  def test_download_false_fetches_no_weights
    start(download: false) do |ggen|
      error = assert_raises(GGen::Error) { ggen.run("krea2/image.generate", inputs: IMAGE) }
      assert_equal "MODEL_UNAVAILABLE", error.code
    end
  end

  def test_device_selects_the_index_of_a_device_of_the_backend
    start(device: 0).close
    error = assert_raises(GGen::Error) { start(device: 1) }
    assert_match(/unavailable device index/, error.message)
  end

  def test_options_of_a_local_session_are_refused_with_url_and_api_key_without_it
    url = "http://127.0.0.1:1"
    relay = assert_raises(GGen::Error) do
      GGen.open(binary_dir: @bin, url: url, device: 1, backend: "cpu", model_dir: @models)
    end
    assert_equal ["INPUT_INVALID", "model_dir", "model_dir, backend, device: only without url"],
                 [relay.code, relay.field, relay.message]
    local = assert_raises(GGen::Error) { GGen.open(binary_dir: @bin, api_key: "secret") }
    assert_equal %w[INPUT_INVALID api_key], [local.code, local.field]
  end

  def test_bundle_takes_binary_dir_and_backends_together
    [[{ binary_dir: @out }, "backends"], [{ backends: ["cpu"] }, "binary_dir"]].each do |options, field|
      error = assert_raises(GGen::Error) { GGen.bundle(**options) }
      assert_equal ["INPUT_INVALID", field, "binary_dir, backends: only together"],
                   [error.code, error.field, error.message]
    end
  end

  def test_an_unknown_backend_is_refused
    error = assert_raises(GGen::Error) { start(backend: "opengl") }
    assert_equal %w[INPUT_INVALID backend], [error.code, error.field]
  end

  def test_health_reports_the_device_and_the_loaded_model_and_fails_once_closed
    ggen = start
    idle = ggen.health
    assert_equal "cpu", idle[:backend]
    assert_equal 0, idle[:device]
    assert_nil idle[:loaded]
    ggen.run("krea2/image.generate", inputs: IMAGE)
    assert_equal "krea2", ggen.health.dig(:loaded, :family)
    ggen.close
    assert_raises(GGen::Error) { ggen.health }
  end

  def test_a_missing_binary_with_download_false_is_binary_unavailable
    empty = Support.temp("empty")
    %w[cpu auto].each do |backend|
      error = assert_raises(GGen::Error) { GGen.open(binary_dir: empty, backend: backend, download: false) }
      assert_equal "BINARY_UNAVAILABLE", error.code
    end
  ensure
    FileUtils.rm_rf(empty)
  end

  def test_an_interrupted_start_ends_the_process
    dir = Support.temp("hung")
    bin = File.join(dir, GGen::SERVER_VERSION, "#{GGen::Binary.platform}-cpu", "bin")
    FileUtils.mkdir_p(bin)
    File.write(File.join(bin, "ggen"), <<~SH)
      #!/bin/sh
      [ "$1" = --version ] && { echo "ggen #{GGen::SERVER_VERSION}"; exit; }
      echo $$ > #{dir}/pid
      exec sleep 30
    SH
    File.chmod(0o755, File.join(bin, "ggen"))
    assert_raises(Timeout::Error) { Timeout.timeout(1) { GGen.open(binary_dir: dir, backend: "cpu") } }
    pid = File.read(File.join(dir, "pid")).to_i
    assert_raises(Errno::ESRCH) { Process.kill(0, pid) }
  ensure
    FileUtils.rm_rf(dir)
  end

  def test_an_unreadable_event_fails_its_job_and_the_session_serves_the_next
    skip "shell script binaries" if Gem.win_platform?
    dir = Support.temp("unreadable")
    bin = File.join(dir, GGen::SERVER_VERSION, "#{GGen::Binary.platform}-cpu", "bin")
    FileUtils.mkdir_p(bin)
    File.write(File.join(bin, "ggen"), <<~SH)
      #!/bin/sh
      [ "$1" = --version ] && { echo "ggen #{GGen::SERVER_VERSION}"; exit; }
      echo '{"type":"ready","health":{"backend":"cpu"}}'
      read -r line
      echo '{"type":"failed","id":"job","error":{"code":"INTERNAL","message":"x"}}'
      read -r line
      echo '{"type":"failed","id":"job","error":{"code":"INTERNAL","message":"next"},"log":[]}'
      exec cat >/dev/null
    SH
    File.chmod(0o755, File.join(bin, "ggen"))
    Timeout.timeout(10) do
      GGen.open(binary_dir: dir, backend: "cpu") do |ggen|
        messages = 2.times.map do
          assert_raises(GGen::Error) { ggen.run("krea2/image.generate", inputs: IMAGE, id: "job") }.message
        end
        assert_match(/\Aan unreadable event: /, messages[0])
        assert_equal "next", messages[1]
      end
    end
  ensure
    FileUtils.rm_rf(dir) if dir
  end

  def test_a_binary_dir_that_is_a_file_is_binary_unavailable
    file = File.join(@out, "file")
    File.write(file, "")
    error = assert_raises(GGen::Error) { GGen.open(binary_dir: file, backend: "cpu") }
    assert_equal "BINARY_UNAVAILABLE", error.code
  end

  def test_a_session_that_fails_to_start_reports_its_error
    port = TCPServer.open("127.0.0.1", 0).then { |s| s.addr[1].tap { s.close } }
    assert_raises(GGen::Error) { GGen.open(binary_dir: @bin, url: "http://127.0.0.1:#{port}") }
  end

  def test_url_relays_jobs_to_a_server_with_the_api_key
    Support.serve(["--engine", "fake", "--model-dir", @models], { "GGEN_API_KEY" => "secret" }) do |port|
      url = "http://127.0.0.1:#{port}"
      GGen.open(binary_dir: @bin, url: url, api_key: "secret", download: false) do |ggen|
        assert_equal 256, ggen.run("krea2/image.generate", inputs: IMAGE)[:image].height
        assert_equal "krea2", ggen.health.dig(:loaded, :family)
      end
      assert_raises(GGen::Error) { GGen.open(binary_dir: @bin, url: url, api_key: "wrong") }
    end
  end

  def test_serve_starts_a_server_that_url_relays_to_and_close_ends_it
    server = GGen.serve(**options, host: "0.0.0.0", api_key: "secret")
    begin
      assert_equal ["cpu", "0.0.0.0", "http://127.0.0.1:#{server.port}"], [server.backend, server.host, server.url]
      GGen.open(binary_dir: @bin, url: server.url, api_key: "secret") do |ggen|
        assert_equal 256, ggen.run("krea2/image.generate", inputs: IMAGE)[:image].height
      end
    ensure
      server.close
    end
    assert_nil server.wait
    assert_raises(Errno::ESRCH) { Process.kill(0, server.pid) }
  end

  def test_serve_with_a_block_returns_its_value_and_closes
    server = nil
    value = GGen.serve(**options) do |s|
      server = s
      :done
    end
    assert_equal :done, value
    assert server.closed?
  end

  def test_the_callers_api_key_is_not_passed_on
    ENV["GGEN_API_KEY"] = "secret"
    GGen.serve(**options) { |server| GGen.open(binary_dir: @bin, url: server.url) { nil } }
    GGen.serve(**options, api_key: "secret") do |server|
      error = assert_raises(GGen::Error) { GGen.open(binary_dir: @bin, url: server.url) }
      assert_equal "UNAUTHORIZED", error.code
    end
  ensure
    ENV.delete("GGEN_API_KEY")
  end

  def test_an_empty_api_key_starts_no_server
    assert_raises(GGen::Error) { GGen.serve(**options, api_key: "") }
  end

  def test_a_server_that_fails_to_start_reports_its_error
    error = assert_raises(GGen::Error) { GGen.serve(**options, host: "localhost") }
    assert_equal "PROCESS_EXITED", error.code
    assert_match(/localhost/, error.stderr)
  end

  def test_a_server_whose_first_line_is_not_the_listening_event_is_process_exited
    skip "a shell script binary" if Gem.win_platform?
    dir = Support.temp("null")
    bin = File.join(dir, GGen::SERVER_VERSION, "#{GGen::Binary.platform}-cpu", "bin")
    FileUtils.mkdir_p(bin)
    File.write(File.join(bin, "ggen"), <<~SH)
      #!/bin/sh
      [ "$1" = --version ] && { echo "ggen #{GGen::SERVER_VERSION}"; exit; }
      echo null
      exec sleep 60
    SH
    File.chmod(0o755, File.join(bin, "ggen"))
    error = assert_raises(GGen::Error) { Timeout.timeout(10) { GGen.serve(binary_dir: dir, backend: "cpu") } }
    assert_equal "PROCESS_EXITED", error.code
  ensure
    FileUtils.rm_rf(dir)
  end

  def test_a_server_that_exits_on_its_own_fails_wait
    server = GGen.serve(**options)
    Process.kill("KILL", server.pid)
    error = assert_raises(GGen::Error) { server.wait }
    assert_equal "PROCESS_EXITED", error.code
  end

  def test_open_with_a_block_returns_its_value_and_closes
    ggen = nil
    value = start do |g|
      ggen = g
      :done
    end
    assert_equal :done, value
    assert ggen.closed?
  end

  def test_a_session_from_before_a_fork_is_refused_in_the_child_and_still_closes_in_the_parent
    skip_without_fork
    ggen = start
    reader, writer = IO.pipe
    child = fork do
      reader.close
      outcome = begin
        ggen.run("krea2/image.generate", inputs: IMAGE)
        "generated"
      rescue GGen::Error => e
        e.code
      end
      ggen.close
      own = start { |g| g.run("krea2/image.generate", inputs: IMAGE)[:image].width }
      writer.puts("#{outcome} #{own}")
      writer.close
      exit!(0)
    end
    writer.close
    assert_equal "PROCESS_EXITED 256", reader.read.strip
    Process.wait(child)
    pid = ggen.pid
    assert ggen.run("krea2/image.generate", inputs: IMAGE)[:image]
    ggen.close
    assert_raises(Errno::ESRCH) { Process.kill(0, pid) }
  end

  def test_a_job_from_before_a_fork_fails_in_the_child
    skip_without_fork
    start do |ggen|
      job = ggen.submit("stable_audio/audio.generate", inputs: RAIN, params: { steps: 1000 })
      reader, writer = IO.pipe
      child = fork do
        reader.close
        code = begin
          Timeout.timeout(5) { job.result }
          "succeeded"
        rescue GGen::Error => e
          e.code
        rescue Timeout::Error
          "waited"
        end
        writer.puts(code)
        writer.close
        exit!(0)
      end
      writer.close
      assert_equal "PROCESS_EXITED", reader.read.strip
      Process.wait(child)
      job.cancel
    end
  end

  def test_close_in_a_progress_block_is_refused_and_leaves_the_session_open
    start do |ggen|
      job = ggen.submit("krea2/image.generate", inputs: IMAGE) { |p| ggen.close if p.status == "running" }
      assert_raises(ThreadError) { job.result }
      refute ggen.closed?
      assert ggen.run("krea2/image.generate", inputs: IMAGE)[:image]
    end
  end

  def test_a_session_open_while_a_child_lives_ends_at_close
    skip_without_fork
    ggen = start
    child = fork { sleep 30 }
    begin
      Timeout.timeout(10) { ggen.close }
    ensure
      Process.kill("KILL", child)
      Process.wait(child)
    end
  end

  def test_a_server_serving_while_a_child_lives_ends_at_close
    skip_without_fork
    server = GGen.serve(binary_dir: @bin, model_dir: @models, backend: "cpu", engine: "fake")
    child = fork { sleep 30 }
    begin
      Timeout.timeout(10) { server.close }
    ensure
      Process.kill("KILL", child)
      Process.wait(child)
    end
  end

  def test_an_unknown_kind_is_rejected
    start do |ggen|
      error = assert_raises(GGen::Error) { ggen.run("constructor", inputs: IMAGE) }
      refute_nil error.code
    end
  end
end
