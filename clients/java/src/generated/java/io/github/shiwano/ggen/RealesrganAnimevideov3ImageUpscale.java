// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code realesrgan:animevideov3/image.upscale}. */
public final class RealesrganAnimevideov3ImageUpscale
    extends GGenRequest<RealesrganAnimevideov3ImageUpscale.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenImageFormats formats;
  private Components components;

  /** An empty request. */
  public RealesrganAnimevideov3ImageUpscale() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public RealesrganAnimevideov3ImageUpscale inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public RealesrganAnimevideov3ImageUpscale params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenImageFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public RealesrganAnimevideov3ImageUpscale formats(GGenImageFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public RealesrganAnimevideov3ImageUpscale components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("realesrgan:animevideov3/image.upscale", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenImage.class, "image"),
        Json.convert(result.request(), RealesrganAnimevideov3ImageUpscale.class));
  }

  /** The inputs of {@code realesrgan:animevideov3/image.upscale}. */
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

  /** The params of {@code realesrgan:animevideov3/image.upscale}; null takes the default. */
  public static final class Params {

    /** No values. */
    public Params() {}
  }

  /** The components of {@code realesrgan:animevideov3/image.upscale}; null takes the default. */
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

  /** The result of {@code realesrgan:animevideov3/image.upscale}. */
  public static final class Result {
    private final GGenImage image;
    private final RealesrganAnimevideov3ImageUpscale request;

    Result(GGenImage image, RealesrganAnimevideov3ImageUpscale request) {
      this.image = image;
      this.request = request;
    }

    /** The output {@code image}. */
    public GGenImage image() {
      return image;
    }

    /** The request as run, with defaults and the seed filled in. */
    public RealesrganAnimevideov3ImageUpscale request() {
      return request;
    }
  }
}
