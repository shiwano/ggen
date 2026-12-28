package io.github.shiwano.ggen;

import java.util.function.Consumer;

/** The options of {@link GGen#open}. */
public final class GGenOptions extends LocalOptions<GGenOptions> {
  String url;
  GGenRunpodOptions runpod;
  Consumer<GGenProvision> onProvision;
  Integer outputTtl;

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

  /**
   * Sets the API key of the server of {@link #url}, or the {@code GGEN_API_KEY} of the Pod's server
   * with {@link #runpod}. With {@link #runpod} it defaults to a new Pod's random key, or a reused
   * Pod's own.
   */
  public GGenOptions apiKey(String apiKey) {
    this.apiKey = apiKey;
    return this;
  }

  /**
   * Relays jobs to a {@code ggen serve} on a Runpod Pod it starts, through the CPU binary, Metal's
   * on macOS arm64. The tokens are passed to the Pod.
   */
  public GGenOptions runpod(GGenRunpodOptions runpod) {
    this.runpod = runpod;
    return this;
  }

  /**
   * Calls {@code onProvision} until the Pod of {@link #runpod} answers; what it throws fails {@link
   * GGen#open}.
   */
  public GGenOptions onProvision(Consumer<GGenProvision> onProvision) {
    this.onProvision = onProvision;
    return this;
  }

  /** Sets the seconds a finished job and its unsaved outputs last. The default is 3600. */
  public GGenOptions outputTtl(int outputTtl) {
    this.outputTtl = outputTtl;
    return this;
  }
}
