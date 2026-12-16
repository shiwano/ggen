package io.github.shiwano.ggen;

import java.io.FilterInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.time.Duration;
import java.util.concurrent.TimeUnit;

/** A response body whose read fails once it waits {@link #timeout} for data. */
final class IdleBody extends FilterInputStream {
  static volatile Duration timeout = Duration.ofSeconds(60);

  private final long timeoutNanos = timeout.toNanos();
  private final Thread watch;
  private volatile long readSince;
  private volatile boolean reading;
  private volatile boolean idle;

  IdleBody(InputStream in) {
    super(in);
    watch = Thread.ofVirtual().name("ggen-download-watch").start(this::watch);
  }

  private void watch() {
    try {
      for (; ; ) {
        long left = reading ? timeoutNanos - (System.nanoTime() - readSince) : timeoutNanos;
        if (left <= 0) {
          break;
        }
        TimeUnit.NANOSECONDS.sleep(left);
      }
    } catch (InterruptedException e) {
      return;
    }
    idle = true;
    try {
      in.close();
    } catch (IOException ignored) {
      // The read that is waiting reports the timeout.
    }
  }

  private IOException idleError() {
    return new IOException("no data for " + timeoutNanos / 1_000_000_000 + " s");
  }

  @Override
  public int read() throws IOException {
    byte[] one = new byte[1];
    return read(one, 0, 1) <= 0 ? -1 : one[0] & 0xff;
  }

  @Override
  public int read(byte[] b, int off, int len) throws IOException {
    int n;
    readSince = System.nanoTime();
    reading = true;
    try {
      n = in.read(b, off, len);
    } catch (IOException e) {
      if (idle) {
        throw idleError();
      }
      throw e;
    } finally {
      reading = false;
    }
    if (idle) {
      throw idleError();
    }
    return n;
  }

  @Override
  public void close() throws IOException {
    watch.interrupt();
    super.close();
  }
}
