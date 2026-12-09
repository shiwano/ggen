package io.github.shiwano.ggen;

/**
 * A model file in place of a component's registered default.
 *
 * @param file the path relative to a model dir
 * @param sha256 the digest checked when the file is downloaded from {@code url}
 * @param url the HTTP or HTTPS source used when {@code file} is missing
 */
public record GGenComponent(String file, String sha256, String url) {
  /** The file at {@code file}, relative to a model dir. */
  public static GGenComponent of(String file) {
    return new GGenComponent(file, null, null);
  }
}
