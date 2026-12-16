// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code kandinsky_imagesr/image.upscale}. */
public final class KandinskyImagesrImageUpscale
    extends GGenRequest<KandinskyImagesrImageUpscale.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenImageFormats formats;
  private Components components;

  /** An empty request. */
  public KandinskyImagesrImageUpscale() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public KandinskyImagesrImageUpscale inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public KandinskyImagesrImageUpscale params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenImageFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public KandinskyImagesrImageUpscale formats(GGenImageFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public KandinskyImagesrImageUpscale components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("kandinsky_imagesr/image.upscale", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenImage.class, "image"),
        Json.convert(result.request(), KandinskyImagesrImageUpscale.class));
  }

  /** The inputs of {@code kandinsky_imagesr/image.upscale}. */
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

  /** The params of {@code kandinsky_imagesr/image.upscale}; null takes the default. */
  public static final class Params {
    private Integer scale;

    /** No values. */
    public Params() {}

    /** The value of {@code scale}, or null. */
    public Integer scale() {
      return scale;
    }

    /** Sets {@code scale}. */
    public Params scale(int scale) {
      this.scale = scale;
      return this;
    }
  }

  /** The components of {@code kandinsky_imagesr/image.upscale}; null takes the default. */
  public static final class Components {
    private GGenComponent diffusionModel;
    private GGenComponent vae;

    /** No components. */
    public Components() {}

    /** The value of {@code diffusionModel}, or null. */
    public GGenComponent diffusionModel() {
      return diffusionModel;
    }

    /** Sets {@code diffusionModel}. */
    public Components diffusionModel(GGenComponent diffusionModel) {
      this.diffusionModel = diffusionModel;
      return this;
    }

    /** The value of {@code vae}, or null. */
    public GGenComponent vae() {
      return vae;
    }

    /** Sets {@code vae}. */
    public Components vae(GGenComponent vae) {
      this.vae = vae;
      return this;
    }
  }

  /** The result of {@code kandinsky_imagesr/image.upscale}. */
  public static final class Result {
    private final GGenImage image;
    private final KandinskyImagesrImageUpscale request;

    Result(GGenImage image, KandinskyImagesrImageUpscale request) {
      this.image = image;
      this.request = request;
    }

    /** The output {@code image}. */
    public GGenImage image() {
      return image;
    }

    /** The request as run, with defaults and the seed filled in. */
    public KandinskyImagesrImageUpscale request() {
      return request;
    }
  }
}
