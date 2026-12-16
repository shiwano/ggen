// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code minimax_h3_image/image.edit}. */
public final class MinimaxH3ImageImageEdit extends GGenRequest<MinimaxH3ImageImageEdit.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenImageFormats formats;
  private Components components;

  /** An empty request. */
  public MinimaxH3ImageImageEdit() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public MinimaxH3ImageImageEdit inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public MinimaxH3ImageImageEdit params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenImageFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public MinimaxH3ImageImageEdit formats(GGenImageFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public MinimaxH3ImageImageEdit components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("minimax_h3_image/image.edit", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenImage.class, "image"),
        Json.convert(result.request(), MinimaxH3ImageImageEdit.class));
  }

  /** The inputs of {@code minimax_h3_image/image.edit}. */
  public static final class Inputs {
    private Integer height;
    private List<GGenMedia> images;
    private String prompt;
    private Integer width;

    /** No values. */
    public Inputs() {}

    /** The value of {@code height}, or null. */
    public Integer height() {
      return height;
    }

    /** Sets {@code height}. */
    public Inputs height(int height) {
      this.height = height;
      return this;
    }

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

    /** The value of {@code prompt}, or null. */
    public String prompt() {
      return prompt;
    }

    /** Sets {@code prompt}. */
    public Inputs prompt(String prompt) {
      this.prompt = prompt;
      return this;
    }

    /** The value of {@code width}, or null. */
    public Integer width() {
      return width;
    }

    /** Sets {@code width}. */
    public Inputs width(int width) {
      this.width = width;
      return this;
    }
  }

  /** The params of {@code minimax_h3_image/image.edit}; null takes the default. */
  public static final class Params {
    private Double cfgScale;
    private String sampler;
    private String scheduler;
    private Long seed;
    private Integer steps;

    /** No values. */
    public Params() {}

    /** The value of {@code cfgScale}, or null. */
    public Double cfgScale() {
      return cfgScale;
    }

    /** Sets {@code cfgScale}. */
    public Params cfgScale(double cfgScale) {
      this.cfgScale = cfgScale;
      return this;
    }

    /** The value of {@code sampler}, or null. */
    public String sampler() {
      return sampler;
    }

    /** Sets {@code sampler}. */
    public Params sampler(String sampler) {
      this.sampler = sampler;
      return this;
    }

    /** The value of {@code scheduler}, or null. */
    public String scheduler() {
      return scheduler;
    }

    /** Sets {@code scheduler}. */
    public Params scheduler(String scheduler) {
      this.scheduler = scheduler;
      return this;
    }

    /** The value of {@code seed}, or null. */
    public Long seed() {
      return seed;
    }

    /** Sets {@code seed}. */
    public Params seed(long seed) {
      this.seed = seed;
      return this;
    }

    /** The value of {@code steps}, or null. */
    public Integer steps() {
      return steps;
    }

    /** Sets {@code steps}. */
    public Params steps(int steps) {
      this.steps = steps;
      return this;
    }
  }

  /** The components of {@code minimax_h3_image/image.edit}; null takes the default. */
  public static final class Components {
    private GGenComponentWithLoras diffusionModel;
    private GGenComponent llm;
    private GGenComponent vae;

    /** No components. */
    public Components() {}

    /** The value of {@code diffusionModel}, or null. */
    public GGenComponentWithLoras diffusionModel() {
      return diffusionModel;
    }

    /** Sets {@code diffusionModel}. */
    public Components diffusionModel(GGenComponentWithLoras diffusionModel) {
      this.diffusionModel = diffusionModel;
      return this;
    }

    /** The value of {@code llm}, or null. */
    public GGenComponent llm() {
      return llm;
    }

    /** Sets {@code llm}. */
    public Components llm(GGenComponent llm) {
      this.llm = llm;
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

  /** The result of {@code minimax_h3_image/image.edit}. */
  public static final class Result {
    private final GGenImage image;
    private final MinimaxH3ImageImageEdit request;

    Result(GGenImage image, MinimaxH3ImageImageEdit request) {
      this.image = image;
      this.request = request;
    }

    /** The output {@code image}. */
    public GGenImage image() {
      return image;
    }

    /** The request as run, with defaults and the seed filled in. */
    public MinimaxH3ImageImageEdit request() {
      return request;
    }
  }
}
