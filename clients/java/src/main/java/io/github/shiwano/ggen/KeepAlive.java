package io.github.shiwano.ggen;

/** A non-daemon thread that runs while anything is held. */
final class KeepAlive {
  private int held;

  synchronized void hold() {
    if (held++ == 0) {
      Thread.ofPlatform().name("ggen-keep-alive").start(this::await);
    }
  }

  synchronized void release() {
    if (--held == 0) {
      notifyAll();
    }
  }

  private synchronized void await() {
    while (held > 0) {
      try {
        wait();
      } catch (InterruptedException e) {
        return;
      }
    }
  }
}
