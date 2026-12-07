# frozen_string_literal: true

class GGen
  # `status` and the `progress` of its stage joined. `queue_position` is set while queued;
  # `stage`, `completed` and `total` while running.
  Progress = Data.define(:status, :queue_position, :stage, :completed, :total)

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
      @progress = Progress.new(status: "queued", queue_position: nil, stage: nil, completed: nil, total: nil)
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
      @session.cancel(@id) unless done?
      nil
    end

    # @api private
    def handle(message)
      case message[:type]
      when "status"
        @progress = Progress.new(status: message[:status], queue_position: message[:queuePosition],
                                 stage: nil, completed: nil, total: nil)
        @on_progress&.call(@progress)
      when "progress"
        progress = message[:progress]
        @progress = @progress.with(stage: progress[:stage], completed: progress[:completed], total: progress[:total])
        @on_progress&.call(@progress)
      when "log"
        @on_log&.call(GGen.log_record(message[:record]))
      end
    end

    # @api private
    def succeed(message)
      value = @convert.call(message)
      settle { @value = value }
    rescue StandardError => e
      reject(e)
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
