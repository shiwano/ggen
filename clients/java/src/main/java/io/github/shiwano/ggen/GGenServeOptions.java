package io.github.shiwano.ggen;

/** The options of {@link GGen#serve}. */
public final class GGenServeOptions extends LocalOptions<GGenServeOptions> {
  String host;
  Integer port;

  /** The defaults. */
  public GGenServeOptions() {}

  @Override
  GGenServeOptions self() {
    return this;
  }

  /** Sets the IP address the server listens on, by default {@code 127.0.0.1}. */
  public GGenServeOptions host(String host) {
    this.host = host;
    return this;
  }

  /** Sets the port the server listens on, by default 0, a free port. */
  public GGenServeOptions port(int port) {
    this.port = port;
    return this;
  }

  /** Sets the API key the server requires of every request. */
  public GGenServeOptions apiKey(String apiKey) {
    this.apiKey = apiKey;
    return this;
  }
}
