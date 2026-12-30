# frozen_string_literal: true

class GGen
  # A job's `status`. `queue_position` is set while queued; `fraction` is the progress of `status`
  # from 0 to 1, or nil while unknown.
  Progress = Data.define(:status, :queue_position, :fraction)

  # A submitted job.
  class Job
    attr_reader :id

    # @api private
    attr_accessor :failure

    # @api private
    def initialize(id, session, on_progress:, on_log:, &convert)
      @id = id
      @session = session
      @on_progress = on_progress
      @on_log = on_log
      @convert = convert
      @lock = Mutex.new
      @settled = ConditionVariable.new
      @done = false
      @error = nil
    end

    # Waits for the job to end; returns its result, or raises its `GGen::Error`.
    def result
      @session.check_waiting
      @lock.synchronize { @settled.wait(@lock) until @done }
      error = @error
      raise error if error

      @value
    end

    def done? = @done

    # Asks the session to cancel the job; `result` then raises a `GGen::Error` of code `CANCELLED`.
    # Does nothing once the job ended. Callable from a signal handler.
    def cancel
      @session.cancel(self) unless done?
      nil
    end

    # @api private
    def handle(message)
      case message[:type]
      when "status"
        @on_progress&.call(Progress.new(status: message[:status], queue_position: message[:queuePosition],
                                        fraction: message[:fraction]))
      when "log"
        @on_log&.call(GGen.log_record(message[:record]))
      end
    end

    # @api private
    def succeed(message)
      value = @convert.call(message)
      settle { @value = value }
    rescue StandardError => e
      reject(Error.unreadable(e))
    end

    # @api private
    def reject(error)
      settle { @error = error }
    end

    private

    def settle
      @lock.synchronize do
        next if @done

        yield
        @done = true
        @settled.broadcast
      end
    end
  end

  # @api private
  def self.log_record(record) = LogRecord.new(level: record[:level], message: record[:message])
end
