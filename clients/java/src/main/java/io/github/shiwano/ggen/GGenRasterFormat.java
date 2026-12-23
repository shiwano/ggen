package io.github.shiwano.ggen;

import com.fasterxml.jackson.annotation.JsonProperty;

/** A raster file format. */
public enum GGenRasterFormat {
  /** Little-endian float32 values. */
  @JsonProperty("f32")
  F32
}
