// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/** A request of {@code moss_image/image.generate}. */
public final class MossImageImageGenerate extends GGenRequest<MossImageImageGenerate.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenImageFormats formats;
  private Components components;

  /** An empty request. */
  public MossImageImageGenerate() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public MossImageImageGenerate inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public MossImageImageGenerate params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenImageFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public MossImageImageGenerate formats(GGenImageFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public MossImageImageGenerate components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("moss_image/image.generate", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenImage.class, "image"),
        Json.convert(result.request(), MossImageImageGenerate.class));
  }

  /** The inputs of {@code moss_image/image.generate}. */
  public static final class Inputs {
    private Integer height;
    private String negativePrompt;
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

    /** The value of {@code negativePrompt}, or null. */
    public String negativePrompt() {
      return negativePrompt;
    }

    /** Sets {@code negativePrompt}. */
    public Inputs negativePrompt(String negativePrompt) {
      this.negativePrompt = negativePrompt;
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

  /** The params of {@code moss_image/image.generate}; null takes the default. */
  public static final class Params {
    private Double cfgScale;
    private Double eta;
    private String sampler;
    private String scheduler;
    private Long seed;
    private Double shift;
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

    /** The value of {@code eta}, or null. */
    public Double eta() {
      return eta;
    }

    /** Sets {@code eta}. */
    public Params eta(double eta) {
      this.eta = eta;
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

    /** The value of {@code shift}, or null. */
    public Double shift() {
      return shift;
    }

    /** Sets {@code shift}. */
    public Params shift(double shift) {
      this.shift = shift;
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

  /** The components of {@code moss_image/image.generate}; null takes the default. */
  public static final class Components {
    private GGenComponentWithLoras diffusionModel;
    private GGenComponent llm;
    private GGenComponent tokenizer;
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

    /** The value of {@code tokenizer}, or null. */
    public GGenComponent tokenizer() {
      return tokenizer;
    }

    /** Sets {@code tokenizer}. */
    public Components tokenizer(GGenComponent tokenizer) {
      this.tokenizer = tokenizer;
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

  /** The result of {@code moss_image/image.generate}. */
  public static final class Result {
    private final GGenImage image;
    private final MossImageImageGenerate request;

    Result(GGenImage image, MossImageImageGenerate request) {
      this.image = image;
      this.request = request;
    }

    /** The output {@code image}. */
    public GGenImage image() {
      return image;
    }

    /** The request as run, with defaults and the seed filled in. */
    public MossImageImageGenerate request() {
      return request;
    }
  }
}
