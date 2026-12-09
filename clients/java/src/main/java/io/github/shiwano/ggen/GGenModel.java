package io.github.shiwano.ggen;

import java.util.Map;

/** A kind with the components that replace its defaults. */
public final class GGenModel {
  private final String kind;
  private Map<String, GGenComponentWithLoras> components;

  /** The default components of {@code kind}, such as {@code krea2/image.generate}. */
  public GGenModel(String kind) {
    this.kind = kind;
  }

  /** The kind. */
  public String kind() {
    return kind;
  }

  /** The components that replace the defaults, or null. */
  public Map<String, GGenComponentWithLoras> components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public GGenModel components(Map<String, GGenComponentWithLoras> components) {
    this.components = components;
    return this;
  }
}
