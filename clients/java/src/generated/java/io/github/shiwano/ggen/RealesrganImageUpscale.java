// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code realesrgan/image.upscale}. */
public final class RealesrganImageUpscale extends GGenRequest<RealesrganImageUpscale.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenImageFormats formats;
  private Components components;

  /** An empty request. */
  public RealesrganImageUpscale() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public RealesrganImageUpscale inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public RealesrganImageUpscale params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenImageFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public RealesrganImageUpscale formats(GGenImageFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public RealesrganImageUpscale components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("realesrgan/image.upscale", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenImage.class, "image"),
        Json.convert(result.request(), RealesrganImageUpscale.class));
  }

  /** The inputs of {@code realesrgan/image.upscale}. */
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

  /** The params of {@code realesrgan/image.upscale}; null takes the default. */
  public static final class Params {

    /** No values. */
    public Params() {}
  }

  /** The components of {@code realesrgan/image.upscale}; null takes the default. */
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

  /** The result of {@code realesrgan/image.upscale}. */
  public static final class Result {
    private final GGenImage image;
    private final RealesrganImageUpscale request;

    Result(GGenImage image, RealesrganImageUpscale request) {
      this.image = image;
      this.request = request;
    }

    /** The output {@code image}. */
    public GGenImage image() {
      return image;
    }

    /** The request as run, with defaults and the seed filled in. */
    public RealesrganImageUpscale request() {
      return request;
    }
  }
}
