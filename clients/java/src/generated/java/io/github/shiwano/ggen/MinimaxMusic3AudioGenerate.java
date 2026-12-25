// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/** A request of {@code minimax_music3/audio.generate}. */
public final class MinimaxMusic3AudioGenerate
    extends GGenRequest<MinimaxMusic3AudioGenerate.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenAudioFormats formats;
  private Components components;

  /** An empty request. */
  public MinimaxMusic3AudioGenerate() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public MinimaxMusic3AudioGenerate inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public MinimaxMusic3AudioGenerate params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenAudioFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public MinimaxMusic3AudioGenerate formats(GGenAudioFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public MinimaxMusic3AudioGenerate components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("minimax_music3/audio.generate", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "audio"),
        Json.convert(result.request(), MinimaxMusic3AudioGenerate.class));
  }

  /** The inputs of {@code minimax_music3/audio.generate}. */
  public static final class Inputs {
    private String lyrics;
    private String prompt;

    /** No values. */
    public Inputs() {}

    /** The value of {@code lyrics}, or null. */
    public String lyrics() {
      return lyrics;
    }

    /** Sets {@code lyrics}. */
    public Inputs lyrics(String lyrics) {
      this.lyrics = lyrics;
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

  /** The params of {@code minimax_music3/audio.generate}; null takes the default. */
  public static final class Params {
    private Double arCfgScale;
    private Double cfgScale;
    private Double maxDuration;
    private Long seed;
    private Integer steps;
    private Integer topK;

    /** No values. */
    public Params() {}

    /** The value of {@code arCfgScale}, or null. */
    public Double arCfgScale() {
      return arCfgScale;
    }

    /** Sets {@code arCfgScale}. */
    public Params arCfgScale(double arCfgScale) {
      this.arCfgScale = arCfgScale;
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

    /** The value of {@code maxDuration}, or null. */
    public Double maxDuration() {
      return maxDuration;
    }

    /** Sets {@code maxDuration}. */
    public Params maxDuration(double maxDuration) {
      this.maxDuration = maxDuration;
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

    /** The value of {@code topK}, or null. */
    public Integer topK() {
      return topK;
    }

    /** Sets {@code topK}. */
    public Params topK(int topK) {
      this.topK = topK;
      return this;
    }
  }

  /** The components of {@code minimax_music3/audio.generate}; null takes the default. */
  public static final class Components {
    private GGenComponent conditionEncoder;
    private GGenComponent conditionEncoderConfig;
    private GGenComponent config;
    private GGenComponent languageModelConfig;
    private GGenComponent model;
    private GGenComponent rvqDepthDecoder;
    private GGenComponent rvqDepthDecoderConfig;
    private GGenComponent tokenizer;
    private GGenComponent tokenizerConfig;
    private GGenComponent transformer;
    private GGenComponent transformerConfig;
    private GGenComponent vocoder;
    private GGenComponent vocoderConfig;

    /** No components. */
    public Components() {}

    /** The value of {@code conditionEncoder}, or null. */
    public GGenComponent conditionEncoder() {
      return conditionEncoder;
    }

    /** Sets {@code conditionEncoder}. */
    public Components conditionEncoder(GGenComponent conditionEncoder) {
      this.conditionEncoder = conditionEncoder;
      return this;
    }

    /** The value of {@code conditionEncoderConfig}, or null. */
    public GGenComponent conditionEncoderConfig() {
      return conditionEncoderConfig;
    }

    /** Sets {@code conditionEncoderConfig}. */
    public Components conditionEncoderConfig(GGenComponent conditionEncoderConfig) {
      this.conditionEncoderConfig = conditionEncoderConfig;
      return this;
    }

    /** The value of {@code config}, or null. */
    public GGenComponent config() {
      return config;
    }

    /** Sets {@code config}. */
    public Components config(GGenComponent config) {
      this.config = config;
      return this;
    }

    /** The value of {@code languageModelConfig}, or null. */
    public GGenComponent languageModelConfig() {
      return languageModelConfig;
    }

    /** Sets {@code languageModelConfig}. */
    public Components languageModelConfig(GGenComponent languageModelConfig) {
      this.languageModelConfig = languageModelConfig;
      return this;
    }

    /** The value of {@code model}, or null. */
    public GGenComponent model() {
      return model;
    }

    /** Sets {@code model}. */
    public Components model(GGenComponent model) {
      this.model = model;
      return this;
    }

    /** The value of {@code rvqDepthDecoder}, or null. */
    public GGenComponent rvqDepthDecoder() {
      return rvqDepthDecoder;
    }

    /** Sets {@code rvqDepthDecoder}. */
    public Components rvqDepthDecoder(GGenComponent rvqDepthDecoder) {
      this.rvqDepthDecoder = rvqDepthDecoder;
      return this;
    }

    /** The value of {@code rvqDepthDecoderConfig}, or null. */
    public GGenComponent rvqDepthDecoderConfig() {
      return rvqDepthDecoderConfig;
    }

    /** Sets {@code rvqDepthDecoderConfig}. */
    public Components rvqDepthDecoderConfig(GGenComponent rvqDepthDecoderConfig) {
      this.rvqDepthDecoderConfig = rvqDepthDecoderConfig;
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

    /** The value of {@code tokenizerConfig}, or null. */
    public GGenComponent tokenizerConfig() {
      return tokenizerConfig;
    }

    /** Sets {@code tokenizerConfig}. */
    public Components tokenizerConfig(GGenComponent tokenizerConfig) {
      this.tokenizerConfig = tokenizerConfig;
      return this;
    }

    /** The value of {@code transformer}, or null. */
    public GGenComponent transformer() {
      return transformer;
    }

    /** Sets {@code transformer}. */
    public Components transformer(GGenComponent transformer) {
      this.transformer = transformer;
      return this;
    }

    /** The value of {@code transformerConfig}, or null. */
    public GGenComponent transformerConfig() {
      return transformerConfig;
    }

    /** Sets {@code transformerConfig}. */
    public Components transformerConfig(GGenComponent transformerConfig) {
      this.transformerConfig = transformerConfig;
      return this;
    }

    /** The value of {@code vocoder}, or null. */
    public GGenComponent vocoder() {
      return vocoder;
    }

    /** Sets {@code vocoder}. */
    public Components vocoder(GGenComponent vocoder) {
      this.vocoder = vocoder;
      return this;
    }

    /** The value of {@code vocoderConfig}, or null. */
    public GGenComponent vocoderConfig() {
      return vocoderConfig;
    }

    /** Sets {@code vocoderConfig}. */
    public Components vocoderConfig(GGenComponent vocoderConfig) {
      this.vocoderConfig = vocoderConfig;
      return this;
    }
  }

  /** The result of {@code minimax_music3/audio.generate}. */
  public static final class Result {
    private final GGenAudio audio;
    private final MinimaxMusic3AudioGenerate request;

    Result(GGenAudio audio, MinimaxMusic3AudioGenerate request) {
      this.audio = audio;
      this.request = request;
    }

    /** The output {@code audio}. */
    public GGenAudio audio() {
      return audio;
    }

    /** The request as run, with defaults and the seed filled in. */
    public MinimaxMusic3AudioGenerate request() {
      return request;
    }
  }
}
