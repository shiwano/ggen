package io.github.shiwano.ggen;

import java.util.Arrays;
import java.util.List;

/** The Runpod Pod of {@link GGenOptions#runpod}. */
public final class GGenRunpodOptions {
  List<String> gpu;
  String name;
  Integer containerDisk;
  Integer unusedTimeout;
  String apiKey;

  /** No GPU; {@link #gpu} is required to open a session. */
  public GGenRunpodOptions() {}

  /** Sets the GPU IDs, such as {@code NVIDIA A40}, tried in order until one can be placed. */
  public GGenRunpodOptions gpu(String... ids) {
    this.gpu = Arrays.asList(ids.clone());
    return this;
  }

  /** Sets the GPU IDs, as {@link #gpu(String...)}. */
  public GGenRunpodOptions gpu(List<String> ids) {
    this.gpu = ids == null ? null : Arrays.asList(ids.toArray(String[]::new));
    return this;
  }

  /**
   * Sets {@code --runpod-name}: the Pod is {@code ggen-<name>}, and a session of the same name
   * reuses it. The default is a random name.
   */
  public GGenRunpodOptions name(String name) {
    this.name = name;
    return this;
  }

  /**
   * Sets {@code --runpod-container-disk}: the GB of the Pod's container disk, which holds the
   * weights. The default is 100.
   */
  public GGenRunpodOptions containerDisk(int containerDisk) {
    this.containerDisk = containerDisk;
    return this;
  }

  /**
   * Sets {@code --runpod-unused-timeout}: the seconds the Pod stays once no session or job uses it,
   * at least 60. The default is 300. A reused Pod keeps the value it was created with.
   */
  public GGenRunpodOptions unusedTimeout(int unusedTimeout) {
    this.unusedTimeout = unusedTimeout;
    return this;
  }

  /** Sets the API key. The default is the {@code RUNPOD_API_KEY} environment variable. */
  public GGenRunpodOptions apiKey(String apiKey) {
    this.apiKey = apiKey;
    return this;
  }
}
