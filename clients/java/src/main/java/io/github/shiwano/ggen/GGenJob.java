package io.github.shiwano.ggen;

import java.util.concurrent.CompletableFuture;

/**
 * A submitted job. {@link #cancel} cancels it; the job ID stays taken until the session ends the
 * job.
 *
 * @param <R> the result
 */
public final class GGenJob<R> extends CompletableFuture<R> {
  private final String id;
  private volatile Runnable onCancel;

  GGenJob(String id) {
    this.id = id;
  }

  /** The job ID. */
  public String id() {
    return id;
  }

  void onCancel(Runnable onCancel) {
    this.onCancel = onCancel;
  }

  @Override
  public boolean cancel(boolean mayInterruptIfRunning) {
    Runnable action = onCancel;
    if (action != null && !isDone()) {
      action.run();
    }
    return super.cancel(mayInterruptIfRunning);
  }
}
