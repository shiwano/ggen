# frozen_string_literal: true

require "json"
require_relative "child"

class GGen
  # One `ggen serve` process.
  class Server < Child
    # The backend it runs.
    attr_reader :backend
    # The address it listens on.
    attr_reader :host
    attr_reader :port
    # The URL to pass to `GGen.open`: the loopback address when it listens on every address.
    attr_reader :url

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
      @backend = backend
      @lock = Mutex.new
      @closing = false
      super(binary, ["serve", *args, "--exit-on-stdin-eof"], env)
      @exited = Thread.new { exited }
      @exited.report_on_exception = false
    end

    # Reads the listening event, the first line of the process.
    # @api private
    def listening
      line = @stdout.gets("\n")&.force_encoding(Encoding::UTF_8)&.scrub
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
      return if forked?

      @lock.synchronize { @closing = true }
      close_stdin
      wait
      @stdout.close unless @stdout.closed?
      nil
    end

    def closed? = @lock.synchronize { @closing } && !@exited.alive?

    private

    # The error of the exit, nil for status 0.
    def exited
      status, error = wait_exit
      Child.unregister(self)
      error unless status&.success?
    end

    def url_host(host)
      return "127.0.0.1" if host == "0.0.0.0"
      return "[::1]" if host == "::"

      host.include?(":") ? "[#{host}]" : host
    end
  end
end
