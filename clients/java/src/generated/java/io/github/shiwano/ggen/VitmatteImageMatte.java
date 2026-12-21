// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code vitmatte/image.matte}. */
public final class VitmatteImageMatte extends GGenRequest<VitmatteImageMatte.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenImageFormats formats;
  private Components components;

  /** An empty request. */
  public VitmatteImageMatte() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public VitmatteImageMatte inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public VitmatteImageMatte params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenImageFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public VitmatteImageMatte formats(GGenImageFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public VitmatteImageMatte components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("vitmatte/image.matte", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenImage.class, "image"),
        result.take(GGenImage.class, "mask"),
        Json.convert(result.request(), VitmatteImageMatte.class));
  }

  /** The inputs of {@code vitmatte/image.matte}. */
  public static final class Inputs {
    private List<GGenMedia> images;
    private List<GGenMedia> masks;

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

    /** The value of {@code masks}, or null. */
    public List<GGenMedia> masks() {
      return masks;
    }

    /** Sets {@code masks}. */
    public Inputs masks(List<GGenMedia> masks) {
      this.masks = masks;
      return this;
    }

    /** Sets {@code masks}. */
    public Inputs masks(GGenMedia... masks) {
      this.masks = List.of(masks);
      return this;
    }

    /** Sets {@code masks} to the files at {@code paths}. */
    public Inputs masks(String... paths) {
      this.masks = Stream.of(paths).map(GGenInputs::media).toList();
      return this;
    }
  }

  /** The params of {@code vitmatte/image.matte}; null takes the default. */
  public static final class Params {
    private Integer inputSize;
    private Integer trimapRadius;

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

    /** The value of {@code trimapRadius}, or null. */
    public Integer trimapRadius() {
      return trimapRadius;
    }

    /** Sets {@code trimapRadius}. */
    public Params trimapRadius(int trimapRadius) {
      this.trimapRadius = trimapRadius;
      return this;
    }
  }

  /** The components of {@code vitmatte/image.matte}; null takes the default. */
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

  /** The result of {@code vitmatte/image.matte}. */
  public static final class Result {
    private final GGenImage image;
    private final GGenImage mask;
    private final VitmatteImageMatte request;

    Result(GGenImage image, GGenImage mask, VitmatteImageMatte request) {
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
    public VitmatteImageMatte request() {
      return request;
    }
  }
}
