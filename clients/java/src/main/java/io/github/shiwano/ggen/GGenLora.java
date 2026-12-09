package io.github.shiwano.ggen;

/**
 * A LoRA adapter.
 *
 * @param file the path relative to a model dir
 * @param sha256 the digest checked when the file is downloaded from {@code url}
 * @param url the HTTP or HTTPS source used when {@code file} is missing
 * @param strength the multiplier of the adapter's weights; null is 1
 */
public record GGenLora(String file, String sha256, String url, Double strength) {
  /** The adapter at {@code file}, relative to a model dir. */
  public static GGenLora of(String file) {
    return new GGenLora(file, null, null, null);
  }

  /** The adapter at {@code file}, relative to a model dir, at {@code strength}. */
  public static GGenLora of(String file, double strength) {
    return new GGenLora(file, null, null, strength);
  }
}
