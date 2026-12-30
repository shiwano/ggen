# frozen_string_literal: true

require "open3"

class GGen
  # A `ggen` process that lives until its stdin ends.
  # @api private
  class Child
    STDERR_TAIL = 16 * 1024

    @live = {} # : Hash[Child, true]
    @live_lock = Mutex.new

    class << self
      # Runs the block, which starts the process of `child`, and registers `child` at once, so that no fork
      # happens in between.
      def register(child)
        @live_lock.synchronize do
          streams = yield
          @live[child] = true
          streams
        end
      end

      def unregister(child)
        @live_lock.synchronize { @live.delete(child) }
      end

      def forking(&) = @live_lock.synchronize(&)

      # In a forked child, which has only the calling thread: drops the parent's pipes so that
      # the parent's `close` ends the process.
      def after_fork
        live = @live.keys
        @live = {} # : Hash[Child, true]
        @live_lock = Mutex.new
        live.each(&:abandon)
      end

      # Starts `binary` without the GGEN_API_KEY of this process.
      def popen3(env, binary, args, &)
        inherited = ENV.to_h.reject { |name, _| name.casecmp?("GGEN_API_KEY") }
        Open3.popen3(inherited.merge(env), [binary, binary], *args, unsetenv_others: true, &) # steep:ignore
      end

      def kill(pid)
        Process.kill("KILL", pid)
      rescue SystemCallError
        nil
      end

      def tail(stderr) = stderr[-STDERR_TAIL..] || stderr

      def exit_error(command, status, stderr)
        signal = status&.termsig
        how = if status.nil? then ""
              elsif signal then " with SIG#{Signal.signame(signal)}"
              else " with #{status.exitstatus}"
              end
        Error.new("PROCESS_EXITED", "#{command} exited#{how}", stderr: stderr)
      end
    end

    # The process ID.
    attr_reader :pid

    def initialize(binary, args, env)
      @binary = binary
      @owner = Process.pid
      @stderr = +""
      @stderr_lock = Mutex.new
      begin
        Child.register(self) { @stdin, @stdout, @stderr_io, @wait = Child.popen3(env, binary, args) }
      rescue SystemCallError => e
        raise Error.new("PROCESS_EXITED", "#{binary}: #{e.message}")
      end
      @pid = @wait.pid
      [@stdin, @stdout, @stderr_io].each(&:binmode)
      @stdin.sync = true
      @stderr_reader = Thread.new { read_stderr }
    end

    # @api private
    def kill = Child.kill(@pid)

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

    def forked? = @forked || Process.pid != @owner

    def stderr = @stderr_lock.synchronize { @stderr.dup }

    def read_stderr
      while (chunk = @stderr_io.readpartial(4096))
        chunk = chunk.force_encoding(Encoding::UTF_8).scrub
        @stderr_lock.synchronize { @stderr = Child.tail(@stderr + chunk) }
      end
    rescue IOError
      nil
    ensure
      @stderr_io.close
    end

    def close_stdin
      @stdin.close
    rescue IOError
      nil
    end

    # Waits for the exit; gives its status and the error it is.
    def wait_exit
      status = @wait.value
      @stderr_reader.join(1)
      [status, Child.exit_error(@binary, status, stderr)]
    end
  end
end
