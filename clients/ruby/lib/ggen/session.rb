# frozen_string_literal: true

require "json"
require "open3"
require "securerandom"

class GGen
  # One `ggen session` process and the JSON lines exchanged with it.
  # @api private
  class Session
    STDERR_TAIL = 16 * 1024
    # The default `--max-job-bytes` of `ggen session`.
    MAX_LINE_BYTES = 16 << 20
    # The deepest nesting of a line that `ggen session` parses.
    MAX_DEPTH = 127

    @live = {} # : Hash[Session, true]
    @live_lock = Mutex.new

    class << self
      # `kill_on_interrupt: false` ends an interrupted start by closing stdin, which lets the process stop
      # what it started, such as a Pod.
      def start(binary, args, env, on_provision: nil, kill_on_interrupt: true)
        session = new(binary, args, env, on_provision: on_provision)
        begin
          outcome = session.started
        rescue Exception # rubocop:disable Lint/RescueException
          session.kill if kill_on_interrupt
          session.close
          raise
        end
        return session unless outcome.is_a?(Exception)

        session.close
        raise outcome
      end

      # Runs the block, which starts the process of `owner`, a session or a server, and registers
      # `owner` at once, so that no fork happens in between.
      def register(owner)
        @live_lock.synchronize do
          streams = yield
          @live[owner] = true
          streams
        end
      end

      def forking(&) = @live_lock.synchronize(&)

      def popen3(env, *command)
        inherited = ENV.to_h.reject { |name, _| name.casecmp?("GGEN_API_KEY") }
        Open3.popen3(inherited.merge(env), *command, unsetenv_others: true)
      end

      def exit_message(binary, status)
        signal = status&.termsig
        how = if status.nil? then ""
              elsif signal then " with SIG#{Signal.signame(signal)}"
              else " with #{status.exitstatus}"
              end
        "#{binary} exited#{how}"
      end

      def unregister(owner)
        @live_lock.synchronize { @live.delete(owner) }
      end

      # In a forked child, which has only the calling thread: drops the parent's pipes so that
      # the parent's `close` ends the process.
      def after_fork
        live = @live.keys
        @live = {} # : Hash[Session | Server, true]
        @live_lock = Mutex.new
        live.each(&:abandon)
      end
    end

    attr_reader :backend, :pid

    def initialize(binary, args, env, on_provision: nil)
      @binary = binary
      @on_provision = on_provision
      @lock = Mutex.new
      @close_lock = Mutex.new
      @pending = {}
      @queries = {}
      @closing = false
      @closed = false
      @exit_error = nil
      @owner = Process.pid
      @stderr = +""
      @started = Queue.new
      @outbox = Queue.new
      begin
        self.class.register(self) { @stdin, @stdout, @stderr_io, @wait = Session.popen3(env, binary, "session", *args) }
      rescue SystemCallError => e
        raise Error.new("PROCESS_EXITED", "#{binary}: #{e.message}")
      end
      @pid = @wait.pid
      @stdin.binmode
      @stdin.sync = true
      @stdout.binmode
      @stderr_io.binmode
      @stderr_reader = Thread.new { read_stderr }
      @writer = Thread.new { write_lines }
      @reader = Thread.new { read_events }
    end

    # The first event: nil once ready, else the error that ended startup.
    def started
      @started.pop
    end

    def stderr = @lock.synchronize { @stderr.dup }

    def submit(id, request, on_progress:, on_log:, &convert)
      id = utf8(id)

      begin
        line = JSON.generate({ type: "submit", id: id, request: request }, max_nesting: MAX_DEPTH)
      rescue JSON::NestingError
        raise Error.new("INPUT_INVALID", "the request nests deeper than #{MAX_DEPTH} levels")
      rescue JSON::GeneratorError => e
        raise Error.new("INPUT_INVALID", "request: #{e.message}")
      end
      if line.bytesize + 1 > MAX_LINE_BYTES
        raise Error.new("PAYLOAD_TOO_LARGE", "the request exceeds #{MAX_LINE_BYTES} bytes")
      end

      job = Job.new(id, self, on_progress: on_progress, on_log: on_log, &convert)
      @lock.synchronize do
        check_open
        raise Error.new("JOB_CONFLICT", "job #{id} is already running") if @pending.key?(id)

        @pending[id] = job
      end
      @outbox << line
      job
    end

    def cancel(job)
      @outbox << job unless @closed
    end

    # Asks the process for the server state now.
    def health
      check_waiting
      id = SecureRandom.uuid
      answer = Queue.new
      @lock.synchronize do
        check_open
        @queries[id] = answer
      end
      @outbox << JSON.generate({ type: "health", id: id })
      result = answer.pop
      raise result if result.is_a?(Exception)

      result
    end

    # Stops the jobs left and waits for the process to exit.
    def close
      return if forked?

      check_waiting
      @close_lock.synchronize do
        return if @closed

        @lock.synchronize { @closing = true }
        @outbox << :close
        [@reader, @writer, @stderr_reader].each(&:join)
        [@stdout, @stderr_io].each(&:close)
        self.class.unregister(self)
        @closed = true
      end
    end

    def closed? = @closed || forked?

    def kill
      Process.kill("KILL", @pid)
    rescue SystemCallError
      nil
    end

    # Refuses to wait in a forked child, and in a progress or log block, which runs on the thread
    # that reads the events.
    def check_waiting
      raise forked_error if forked?
      return unless Thread.current == @reader

      raise ThreadError, "a progress or log block cannot wait for a job or the session"
    end

    # @api private
    def abandon
      @forked = true
      [@stdin, @stdout, @stderr_io].each do |io|
        io&.close
      rescue IOError
        nil
      end
      @pending.each_value { |job| job.reject(forked_error) }
      @pending.clear
      @queries.each_value { |answer| answer << forked_error }
      @queries.clear
    end

    private

    def forked? = @forked || Process.pid != @owner

    def utf8(id)
      raise Error.new("INPUT_INVALID", "id: expected a String", field: "id") unless id.is_a?(String)

      utf8 = id.encode(Encoding::UTF_8)
      raise EncodingError unless utf8.valid_encoding?

      utf8.dup.freeze
    rescue EncodingError
      raise Error.new("INPUT_INVALID", "id: not convertible to UTF-8", field: "id")
    end

    def forked_error
      Error.new("PROCESS_EXITED", "the session belongs to process #{@owner}; open another in process #{Process.pid}")
    end

    def check_open
      raise forked_error if forked?

      exit_error = @exit_error
      raise exit_error if exit_error
      raise Error.new("PROCESS_EXITED", "the session is closed") if @closing
    end

    def read_stderr
      while (chunk = @stderr_io.readpartial(4096))
        chunk = chunk.force_encoding(Encoding::UTF_8).scrub
        @lock.synchronize { @stderr = (@stderr + chunk)[-STDERR_TAIL..] || (@stderr + chunk) }
      end
    rescue IOError
      nil
    end

    def write_lines
      while (item = @outbox.pop) != :close
        if item.is_a?(Job)
          next unless @lock.synchronize { @pending[item.id].equal?(item) }

          item = JSON.generate({ type: "cancel", id: item.id })
        end
        @stdin.write("#{item}\n")
      end
    rescue IOError, SystemCallError
      nil
    ensure
      begin
        @stdin.close
      rescue IOError
        nil
      end
    end

    def read_events
      ready = false
      failed = false
      @stdout.each_line("\n") do |line|
        line.force_encoding(Encoding::UTF_8)
        message = begin
          JSON.parse(line, symbolize_names: true)
        rescue JSON::ParserError
          next
        end
        next unless message.is_a?(Hash)

        if ready
          begin
            receive(message)
          rescue StandardError => e
            refuse(message, e)
          end
        elsif failed
          next
        elsif message[:type] == "provision"
          begin
            @on_provision&.call(message)
          rescue Exception => e # rubocop:disable Lint/RescueException
            failed = true
            @started << e
            @outbox << :close
          end
        elsif message[:type] == "ready"
          ready = true
          @backend = message.dig(:health, :backend)
          @started << nil
        elsif message[:type] == "error"
          @started << Error.from_detail(message[:error], stderr: stderr)
        end
      end
    rescue IOError
      nil
    ensure
      exited
    end

    def exited
      status = @wait.value
      @stderr_reader.join(1)
      error = Error.new("PROCESS_EXITED", self.class.exit_message(@binary, status), stderr: stderr)
      jobs = [] # : Array[Job[untyped]]
      queries = [] # : Array[Thread::Queue[answer]]
      closing = false
      @lock.synchronize do
        @exit_error = error
        jobs = @pending.values
        queries = @queries.values
        closing = @closing
        @pending.clear
        @queries.clear
      end
      @started << error
      @outbox << :close
      jobs.each do |job|
        job.reject(closing ? Error.new("CANCELLED", "the session was closed") : error)
      end
      queries.each { |answer| answer << error }
    end

    def receive(message)
      id = message[:id]
      return unless id

      type = message[:type]
      if %w[health error].include?(type)
        answer = @lock.synchronize { @queries.delete(id) }
        if answer
          answer << (type == "health" ? message[:health] : Error.from_detail(message[:error]))
          return
        end
      end
      job = @lock.synchronize { @pending[id] }
      return unless job

      failure = job.failure
      if failure
        return if %w[status log].include?(type)

        settle(id)
        return job.reject(failure)
      end
      case type
      when "status", "log"
        raise TypeError, "status is not a String" if type == "status" && !message[:status].is_a?(String)
        raise TypeError, "record is not a Hash" if type == "log" && !message[:record].is_a?(Hash)

        notify(job) { job.handle(message) }
      when "succeeded"
        settle(id)
        job.succeed(message)
      when "failed"
        log = message[:log].map { |record| GGen.log_record(record) }
        settle(id)
        job.reject(Error.from_detail(message[:error], log: log))
      when "cancelled"
        settle(id)
        job.reject(Error.new("CANCELLED", "job #{id} was cancelled"))
      when "error"
        settle(id)
        job.reject(Error.from_detail(message[:error]))
      end
    end

    # Fails what waits for an event that cannot be read; a job that has not ended is cancelled.
    def refuse(message, thrown)
      error = Error.unreadable(thrown)
      id = message[:id]
      terminal = %w[succeeded failed cancelled error].include?(message[:type])
      answer = @lock.synchronize { @queries.delete(id) }
      return answer << error if answer

      job = @lock.synchronize { terminal ? @pending.delete(id) : @pending[id] }
      return unless job

      failure = job.failure
      unless failure
        failure = job.failure = error
        cancel(job) unless terminal
      end
      job.reject(failure)
    end

    # A block that raises cancels its own job, which then fails with that exception.
    def notify(job)
      yield
    rescue Exception => e # rubocop:disable Lint/RescueException
      job.failure = e
      cancel(job)
    end

    def settle(id)
      @lock.synchronize { @pending.delete(id) }
    end
  end
end
