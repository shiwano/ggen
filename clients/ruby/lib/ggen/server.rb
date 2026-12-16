# frozen_string_literal: true

require "json"
require "open3"

class GGen
  # One `ggen serve` process.
  class Server
    # The backend it runs.
    attr_reader :backend
    # The address it listens on.
    attr_reader :host
    attr_reader :port
    # The URL to pass to `GGen.open`: the loopback address when it listens on every address.
    attr_reader :url
    # The process ID of `ggen serve`.
    attr_reader :pid

    # @api private
    def self.start(binary, backend, args, env)
      server = new(binary, backend, args, env)
      begin
        server.listening
      rescue Exception # rubocop:disable Lint/RescueException
        server.kill
        server.close
        raise
      end
      server
    end

    # @api private
    def initialize(binary, backend, args, env)
      @binary = binary
      @backend = backend
      @lock = Mutex.new
      @closing = false
      @forked = false
      @stderr = +""
      begin
        Session.register(self) do
          @stdin, @stdout, @stderr_io, @wait = Session.popen3(env, binary, "serve", *args, "--exit-on-stdin-eof")
        end
      rescue SystemCallError => e
        raise Error.new("PROCESS_EXITED", "#{binary}: #{e.message}")
      end
      @pid = @wait.pid
      @stderr_io.binmode
      @stderr_reader = Thread.new { read_stderr }
      @exited = Thread.new { exited }
      @exited.report_on_exception = false
    end

    # Reads the listening event, the first line of the process.
    # @api private
    def listening
      line = @stdout.gets
      error = Error.new("PROCESS_EXITED", "#{@binary}: unexpected output: #{line&.chomp}")
      raise @exited.value || Error.new("PROCESS_EXITED", "#{@binary} exited with 0", stderr: stderr) if line.nil?

      event = begin
        JSON.parse(line)
      rescue JSON::ParserError
        nil
      end
      unless event.is_a?(Hash) && event["event"] == "listening" && event["host"].is_a?(String) &&
             event["port"].is_a?(Integer)
        kill
        raise error
      end
      @host = event["host"]
      @port = event["port"]
      @url = "http://#{url_host(@host)}:#{@port}"
    end

    # Waits for the process to exit. Raises `GGen::Error` with `PROCESS_EXITED` unless it exits with 0
    # or after `close`.
    def wait
      error = @exited.value
      raise error if error && !@lock.synchronize { @closing }

      nil
    end

    # Cancels unfinished jobs and ends the process. Does nothing in a forked child.
    def close
      return if @forked

      @lock.synchronize { @closing = true }
      begin
        @stdin.close
      rescue IOError
        nil
      end
      wait
      @stdout.close unless @stdout.closed?
      nil
    end

    def closed? = @lock.synchronize { @closing } && !@exited.alive?

    # @api private
    def kill
      Process.kill("KILL", @pid)
    rescue SystemCallError
      nil
    end

    # In a forked child, which has only the calling thread: drops the parent's pipes so that
    # the parent's `close` ends the process.
    # @api private
    def abandon
      @forked = true
      [@stdin, @stdout, @stderr_io].each do |io|
        io.close
      rescue IOError
        nil
      end
    end

    private

    def stderr = @lock.synchronize { @stderr.dup }

    def read_stderr
      while (chunk = @stderr_io.readpartial(4096))
        chunk = chunk.force_encoding(Encoding::UTF_8).scrub
        @lock.synchronize do
          @stderr = (@stderr + chunk)[-Session::STDERR_TAIL..] || (@stderr + chunk)
        end
      end
    rescue IOError
      nil
    ensure
      @stderr_io.close
    end

    # The error of the exit, nil for status 0.
    def exited
      status = @wait.value
      Session.unregister(self)
      @stderr_reader.join(1)
      return nil if status.success?

      Error.new("PROCESS_EXITED", Session.exit_message(@binary, status), stderr: stderr)
    end

    def url_host(host)
      return "127.0.0.1" if host == "0.0.0.0"
      return "[::1]" if host == "::"

      host.include?(":") ? "[#{host}]" : host
    end
  end
end
