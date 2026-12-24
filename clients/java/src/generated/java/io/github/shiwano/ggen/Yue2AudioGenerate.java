// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/** A request of {@code yue2/audio.generate}. */
public final class Yue2AudioGenerate extends GGenRequest<Yue2AudioGenerate.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenAudioFormats formats;
  private Components components;

  /** An empty request. */
  public Yue2AudioGenerate() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public Yue2AudioGenerate inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public Yue2AudioGenerate params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenAudioFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public Yue2AudioGenerate formats(GGenAudioFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public Yue2AudioGenerate components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("yue2/audio.generate", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "audio"),
        Json.convert(result.request(), Yue2AudioGenerate.class));
  }

  /** The inputs of {@code yue2/audio.generate}. */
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

  /** The params of {@code yue2/audio.generate}; null takes the default. */
  public static final class Params {
    private Double abcRepetitionPenalty;
    private Double abcTemperature;
    private Integer abcTopK;
    private Double abcTopP;
    private Integer bpm;
    private Double cfgScale;
    private Double lyricsCfgScale;
    private Double maxDuration;
    private String mode;
    private Long seed;
    private Double semanticRepetitionPenalty;
    private Double semanticTemperature;
    private Integer semanticTopK;
    private Double semanticTopP;
    private Integer steps;

    /** No values. */
    public Params() {}

    /** The value of {@code abcRepetitionPenalty}, or null. */
    public Double abcRepetitionPenalty() {
      return abcRepetitionPenalty;
    }

    /** Sets {@code abcRepetitionPenalty}. */
    public Params abcRepetitionPenalty(double abcRepetitionPenalty) {
      this.abcRepetitionPenalty = abcRepetitionPenalty;
      return this;
    }

    /** The value of {@code abcTemperature}, or null. */
    public Double abcTemperature() {
      return abcTemperature;
    }

    /** Sets {@code abcTemperature}. */
    public Params abcTemperature(double abcTemperature) {
      this.abcTemperature = abcTemperature;
      return this;
    }

    /** The value of {@code abcTopK}, or null. */
    public Integer abcTopK() {
      return abcTopK;
    }

    /** Sets {@code abcTopK}. */
    public Params abcTopK(int abcTopK) {
      this.abcTopK = abcTopK;
      return this;
    }

    /** The value of {@code abcTopP}, or null. */
    public Double abcTopP() {
      return abcTopP;
    }

    /** Sets {@code abcTopP}. */
    public Params abcTopP(double abcTopP) {
      this.abcTopP = abcTopP;
      return this;
    }

    /** The value of {@code bpm}, or null. */
    public Integer bpm() {
      return bpm;
    }

    /** Sets {@code bpm}. */
    public Params bpm(int bpm) {
      this.bpm = bpm;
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

    /** The value of {@code lyricsCfgScale}, or null. */
    public Double lyricsCfgScale() {
      return lyricsCfgScale;
    }

    /** Sets {@code lyricsCfgScale}. */
    public Params lyricsCfgScale(double lyricsCfgScale) {
      this.lyricsCfgScale = lyricsCfgScale;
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

    /** The value of {@code mode}, or null. */
    public String mode() {
      return mode;
    }

    /** Sets {@code mode}. */
    public Params mode(String mode) {
      this.mode = mode;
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

    /** The value of {@code semanticRepetitionPenalty}, or null. */
    public Double semanticRepetitionPenalty() {
      return semanticRepetitionPenalty;
    }

    /** Sets {@code semanticRepetitionPenalty}. */
    public Params semanticRepetitionPenalty(double semanticRepetitionPenalty) {
      this.semanticRepetitionPenalty = semanticRepetitionPenalty;
      return this;
    }

    /** The value of {@code semanticTemperature}, or null. */
    public Double semanticTemperature() {
      return semanticTemperature;
    }

    /** Sets {@code semanticTemperature}. */
    public Params semanticTemperature(double semanticTemperature) {
      this.semanticTemperature = semanticTemperature;
      return this;
    }

    /** The value of {@code semanticTopK}, or null. */
    public Integer semanticTopK() {
      return semanticTopK;
    }

    /** Sets {@code semanticTopK}. */
    public Params semanticTopK(int semanticTopK) {
      this.semanticTopK = semanticTopK;
      return this;
    }

    /** The value of {@code semanticTopP}, or null. */
    public Double semanticTopP() {
      return semanticTopP;
    }

    /** Sets {@code semanticTopP}. */
    public Params semanticTopP(double semanticTopP) {
      this.semanticTopP = semanticTopP;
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

  /** The components of {@code yue2/audio.generate}; null takes the default. */
  public static final class Components {
    private GGenComponent generationConfig;
    private GGenComponent model;
    private GGenComponent modelConfig;
    private GGenComponent tokenizer;
    private GGenComponent vae;
    private GGenComponent vaeConfig;

    /** No components. */
    public Components() {}

    /** The value of {@code generationConfig}, or null. */
    public GGenComponent generationConfig() {
      return generationConfig;
    }

    /** Sets {@code generationConfig}. */
    public Components generationConfig(GGenComponent generationConfig) {
      this.generationConfig = generationConfig;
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

    /** The value of {@code modelConfig}, or null. */
    public GGenComponent modelConfig() {
      return modelConfig;
    }

    /** Sets {@code modelConfig}. */
    public Components modelConfig(GGenComponent modelConfig) {
      this.modelConfig = modelConfig;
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

    /** The value of {@code vaeConfig}, or null. */
    public GGenComponent vaeConfig() {
      return vaeConfig;
    }

    /** Sets {@code vaeConfig}. */
    public Components vaeConfig(GGenComponent vaeConfig) {
      this.vaeConfig = vaeConfig;
      return this;
    }
  }

  /** The result of {@code yue2/audio.generate}. */
  public static final class Result {
    private final GGenAudio audio;
    private final Yue2AudioGenerate request;

    Result(GGenAudio audio, Yue2AudioGenerate request) {
      this.audio = audio;
      this.request = request;
    }

    /** The output {@code audio}. */
    public GGenAudio audio() {
      return audio;
    }

    /** The request as run, with defaults and the seed filled in. */
    public Yue2AudioGenerate request() {
      return request;
    }
  }
}
