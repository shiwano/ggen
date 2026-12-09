package io.github.shiwano.ggen;

import java.util.List;

/**
 * A model file with LoRA adapters applied in order. A null {@code file} keeps the registered
 * default.
 *
 * @param file the path relative to a model dir
 * @param sha256 the digest checked when the file is downloaded from {@code url}
 * @param url the HTTP or HTTPS source used when {@code file} is missing
 * @param loras the LoRA adapters
 */
public record GGenComponentWithLoras(String file, String sha256, String url, List<GGenLora> loras) {
  /** The file at {@code file}, relative to a model dir. */
  public static GGenComponentWithLoras of(String file) {
    return new GGenComponentWithLoras(file, null, null, null);
  }

  /** The registered default with {@code loras}. */
  public static GGenComponentWithLoras withLoras(GGenLora... loras) {
    return new GGenComponentWithLoras(null, null, null, List.of(loras));
  }
}
