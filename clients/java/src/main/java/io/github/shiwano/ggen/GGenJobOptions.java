package io.github.shiwano.ggen;

import java.util.function.Consumer;

/** The options of a job. */
public final class GGenJobOptions {
  private String id;
  private Consumer<GGenProgress> onProgress;
  private Consumer<GGenLogRecord> onLog;

  /** No options. */
  public GGenJobOptions() {}

  /**
   * Sets the job ID, a random UUID when null or empty. Resubmitting the ID of a finished job
   * returns its result.
   */
  public GGenJobOptions id(String id) {
    this.id = id;
    return this;
  }

  /**
   * Calls {@code onProgress} with each progress of the job, on a thread of the job, one call at a
   * time. An exception it throws cancels the job and fails it with that exception.
   */
  public GGenJobOptions onProgress(Consumer<GGenProgress> onProgress) {
    this.onProgress = onProgress;
    return this;
  }

  /**
   * Calls {@code onLog} with each line added to the job log, on the thread of {@link #onProgress}.
   */
  public GGenJobOptions onLog(Consumer<GGenLogRecord> onLog) {
    this.onLog = onLog;
    return this;
  }

  String id() {
    return id;
  }

  Consumer<GGenProgress> onProgress() {
    return onProgress;
  }

  Consumer<GGenLogRecord> onLog() {
    return onLog;
  }
}
