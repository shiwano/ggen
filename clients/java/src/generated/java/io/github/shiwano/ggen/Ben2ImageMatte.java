// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code ben2/image.matte}. */
public final class Ben2ImageMatte extends GGenRequest<Ben2ImageMatte.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenImageFormats formats;
  private Components components;

  /** An empty request. */
  public Ben2ImageMatte() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public Ben2ImageMatte inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public Ben2ImageMatte params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenImageFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public Ben2ImageMatte formats(GGenImageFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public Ben2ImageMatte components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("ben2/image.matte", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenImage.class, "image"),
        result.take(GGenImage.class, "mask"),
        Json.convert(result.request(), Ben2ImageMatte.class));
  }

  /** The inputs of {@code ben2/image.matte}. */
  public static final class Inputs {
    private List<GGenMedia> images;

    /** No values. */
    public Inputs() {}

    /** The value of {@code images}, or null. */
    public List<GGenMedia> images() {
      return images;
    }

    /** Sets {@code images}. */
    public Inputs images(List<GGenMedia> images) {
      this.images = images;
      return this;
    }

    /** Sets {@code images}. */
    public Inputs images(GGenMedia... images) {
      this.images = List.of(images);
      return this;
    }

    /** Sets {@code images} to the files at {@code paths}. */
    public Inputs images(String... paths) {
      this.images = Stream.of(paths).map(GGenInputs::media).toList();
      return this;
    }
  }

  /** The params of {@code ben2/image.matte}; null takes the default. */
  public static final class Params {
    private Integer inputSize;
    private Boolean refineForeground;

    /** No values. */
    public Params() {}

    /** The value of {@code inputSize}, or null. */
    public Integer inputSize() {
      return inputSize;
    }

    /** Sets {@code inputSize}. */
    public Params inputSize(int inputSize) {
      this.inputSize = inputSize;
      return this;
    }

    /** The value of {@code refineForeground}, or null. */
    public Boolean refineForeground() {
      return refineForeground;
    }

    /** Sets {@code refineForeground}. */
    public Params refineForeground(boolean refineForeground) {
      this.refineForeground = refineForeground;
      return this;
    }
  }

  /** The components of {@code ben2/image.matte}; null takes the default. */
  public static final class Components {
    private GGenComponent model;

    /** No components. */
    public Components() {}

    /** The value of {@code model}, or null. */
    public GGenComponent model() {
      return model;
    }

    /** Sets {@code model}. */
    public Components model(GGenComponent model) {
      this.model = model;
      return this;
    }
  }

  /** The result of {@code ben2/image.matte}. */
  public static final class Result {
    private final GGenImage image;
    private final GGenImage mask;
    private final Ben2ImageMatte request;

    Result(GGenImage image, GGenImage mask, Ben2ImageMatte request) {
      this.image = image;
      this.mask = mask;
      this.request = request;
    }

    /** The output {@code image}. */
    public GGenImage image() {
      return image;
    }

    /** The output {@code mask}. */
    public GGenImage mask() {
      return mask;
    }

    /** The request as run, with defaults and the seed filled in. */
    public Ben2ImageMatte request() {
      return request;
    }
  }
}
