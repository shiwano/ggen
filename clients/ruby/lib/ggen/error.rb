# frozen_string_literal: true

class GGen
  # One line of a job log.
  LogRecord = Data.define(:level, :message)

  # Every failure of this package. `code` is the server's `ErrorCode`,
  # `BINARY_UNAVAILABLE`, `PROCESS_EXITED` or `CANCELLED`.
  class Error < StandardError
    attr_reader :code, :field, :log, :stderr

    def initialize(code, message, field: nil, log: nil, stderr: nil)
      super(message)
      @code = code
      @field = field
      @log = log
      @stderr = stderr
    end

    def self.from_detail(detail, log: nil, stderr: nil)
      return new("INTERNAL", "an error event without an error", log: log, stderr: stderr) unless detail.is_a?(Hash)

      new(detail[:code], detail[:message], field: detail[:field], log: log, stderr: stderr)
    end

    # The failure of what waits for an event whose reading raised `thrown`.
    # @api private
    def self.unreadable(thrown) = new("INTERNAL", "an unreadable event: #{thrown.message}")
  end
end
