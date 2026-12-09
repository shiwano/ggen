package io.github.shiwano.ggen;

import com.fasterxml.jackson.annotation.JsonProperty;

/** A backend a binary of ggen runs on. */
public enum GGenBackend {
  /** The CPU. */
  @JsonProperty("cpu")
  CPU("cpu"),
  /** NVIDIA GPUs. */
  @JsonProperty("cuda")
  CUDA("cuda"),
  /** AMD GPUs. */
  @JsonProperty("rocm")
  ROCM("rocm"),
  /** GPUs with Vulkan 1.2. */
  @JsonProperty("vulkan")
  VULKAN("vulkan"),
  /** Apple silicon. */
  @JsonProperty("metal")
  METAL("metal");

  private final String value;

  GGenBackend(String value) {
    this.value = value;
  }

  /** The name ggen gives the backend, such as {@code cuda}. */
  public String value() {
    return value;
  }

  static GGenBackend of(String value) {
    for (GGenBackend backend : values()) {
      if (backend.value.equals(value)) {
        return backend;
      }
    }
    return null;
  }

  @Override
  public String toString() {
    return value;
  }
}
