// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/** A request of {@code stable_audio/audio.generate}. */
public final class StableAudioAudioGenerate extends GGenRequest<StableAudioAudioGenerate.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenAudioFormats formats;
  private Components components;

  /** An empty request. */
  public StableAudioAudioGenerate() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public StableAudioAudioGenerate inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public StableAudioAudioGenerate params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenAudioFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public StableAudioAudioGenerate formats(GGenAudioFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public StableAudioAudioGenerate components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("stable_audio/audio.generate", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "audio"),
        Json.convert(result.request(), StableAudioAudioGenerate.class));
  }

  /** The inputs of {@code stable_audio/audio.generate}. */
  public static final class Inputs {
    private String negativePrompt;
    private String prompt;

    /** No values. */
    public Inputs() {}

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
  }

  /** The params of {@code stable_audio/audio.generate}; null takes the default. */
  public static final class Params {
    private Double apgScale;
    private Double cfgScale;
    private Double duration;
    private String sampler;
    private Long seed;
    private Integer steps;

    /** No values. */
    public Params() {}

    /** The value of {@code apgScale}, or null. */
    public Double apgScale() {
      return apgScale;
    }

    /** Sets {@code apgScale}. */
    public Params apgScale(double apgScale) {
      this.apgScale = apgScale;
      return this;
    }

    /** The value of {@code cfgScale}, or null. */
    public Double cfgScale() {
      return cfgScale;
    }

    /** Sets {@code cfgScale}. */
    public Params cfgScale(double cfgScale) {
      this.cfgScale = cfgScale;
      return this;
    }

    /** The value of {@code duration}, or null. */
    public Double duration() {
      return duration;
    }

    /** Sets {@code duration}. */
    public Params duration(double duration) {
      this.duration = duration;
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

  /** The components of {@code stable_audio/audio.generate}; null takes the default. */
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

  /** The result of {@code stable_audio/audio.generate}. */
  public static final class Result {
    private final GGenAudio audio;
    private final StableAudioAudioGenerate request;

    Result(GGenAudio audio, StableAudioAudioGenerate request) {
      this.audio = audio;
      this.request = request;
    }

    /** The output {@code audio}. */
    public GGenAudio audio() {
      return audio;
    }

    /** The request as run, with defaults and the seed filled in. */
    public StableAudioAudioGenerate request() {
      return request;
    }
  }
}
