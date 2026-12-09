package io.github.shiwano.ggen;

/** The options of {@link GGen#open}. */
public final class GGenOptions extends LocalOptions<GGenOptions> {
  String url;

  /** The defaults. */
  public GGenOptions() {}

  @Override
  GGenOptions self() {
    return this;
  }

  /**
   * Relays jobs to the {@code ggen serve} at {@code url} through the CPU binary, Metal's on macOS
   * arm64.
   */
  public GGenOptions url(String url) {
    this.url = url;
    return this;
  }

  /** Sets the API key of the server of {@link #url}. */
  public GGenOptions apiKey(String apiKey) {
    this.apiKey = apiKey;
    return this;
  }
}
