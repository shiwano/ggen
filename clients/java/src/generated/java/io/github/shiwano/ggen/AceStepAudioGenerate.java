// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/** A request of {@code ace_step/audio.generate}. */
public final class AceStepAudioGenerate extends GGenRequest<AceStepAudioGenerate.Result> {
  private Inputs inputs = new Inputs();
  private GGenAudioFormats formats;
  private Components components;

  /** An empty request. */
  public AceStepAudioGenerate() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public AceStepAudioGenerate inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenAudioFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public AceStepAudioGenerate formats(GGenAudioFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public AceStepAudioGenerate components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("ace_step/audio.generate", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "audio"),
        Json.convert(result.request(), AceStepAudioGenerate.class));
  }

  /** The inputs of {@code ace_step/audio.generate}; null takes the default. */
  public static final class Inputs {
    private Integer bpm;
    private Double cfgScale;
    private Integer duration;
    private String keyscale;
    private String language;
    private Double lmCfgScale;
    private Double lmRepetitionPenalty;
    private Double lmTemperature;
    private Integer lmTopK;
    private Double lmTopP;
    private String lyrics;
    private String negativePrompt;
    private String prompt;
    private String sampler;
    private Long seed;
    private Double shift;
    private Integer steps;
    private Boolean thinking;
    private String timesignature;

    /** No values. */
    public Inputs() {}

    /** The value of {@code bpm}, or null. */
    public Integer bpm() {
      return bpm;
    }

    /** Sets {@code bpm}. */
    public Inputs bpm(int bpm) {
      this.bpm = bpm;
      return this;
    }

    /** The value of {@code cfgScale}, or null. */
    public Double cfgScale() {
      return cfgScale;
    }

    /** Sets {@code cfgScale}. */
    public Inputs cfgScale(double cfgScale) {
      this.cfgScale = cfgScale;
      return this;
    }

    /** The value of {@code duration}, or null. */
    public Integer duration() {
      return duration;
    }

    /** Sets {@code duration}. */
    public Inputs duration(int duration) {
      this.duration = duration;
      return this;
    }

    /** The value of {@code keyscale}, or null. */
    public String keyscale() {
      return keyscale;
    }

    /** Sets {@code keyscale}. */
    public Inputs keyscale(String keyscale) {
      this.keyscale = keyscale;
      return this;
    }

    /** The value of {@code language}, or null. */
    public String language() {
      return language;
    }

    /** Sets {@code language}. */
    public Inputs language(String language) {
      this.language = language;
      return this;
    }

    /** The value of {@code lmCfgScale}, or null. */
    public Double lmCfgScale() {
      return lmCfgScale;
    }

    /** Sets {@code lmCfgScale}. */
    public Inputs lmCfgScale(double lmCfgScale) {
      this.lmCfgScale = lmCfgScale;
      return this;
    }

    /** The value of {@code lmRepetitionPenalty}, or null. */
    public Double lmRepetitionPenalty() {
      return lmRepetitionPenalty;
    }

    /** Sets {@code lmRepetitionPenalty}. */
    public Inputs lmRepetitionPenalty(double lmRepetitionPenalty) {
      this.lmRepetitionPenalty = lmRepetitionPenalty;
      return this;
    }

    /** The value of {@code lmTemperature}, or null. */
    public Double lmTemperature() {
      return lmTemperature;
    }

    /** Sets {@code lmTemperature}. */
    public Inputs lmTemperature(double lmTemperature) {
      this.lmTemperature = lmTemperature;
      return this;
    }

    /** The value of {@code lmTopK}, or null. */
    public Integer lmTopK() {
      return lmTopK;
    }

    /** Sets {@code lmTopK}. */
    public Inputs lmTopK(int lmTopK) {
      this.lmTopK = lmTopK;
      return this;
    }

    /** The value of {@code lmTopP}, or null. */
    public Double lmTopP() {
      return lmTopP;
    }

    /** Sets {@code lmTopP}. */
    public Inputs lmTopP(double lmTopP) {
      this.lmTopP = lmTopP;
      return this;
    }

    /** The value of {@code lyrics}, or null. */
    public String lyrics() {
      return lyrics;
    }

    /** Sets {@code lyrics}. */
    public Inputs lyrics(String lyrics) {
      this.lyrics = lyrics;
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

    /** The value of {@code sampler}, or null. */
    public String sampler() {
      return sampler;
    }

    /** Sets {@code sampler}. */
    public Inputs sampler(String sampler) {
      this.sampler = sampler;
      return this;
    }

    /** The value of {@code seed}, or null. */
    public Long seed() {
      return seed;
    }

    /** Sets {@code seed}. */
    public Inputs seed(long seed) {
      this.seed = seed;
      return this;
    }

    /** The value of {@code shift}, or null. */
    public Double shift() {
      return shift;
    }

    /** Sets {@code shift}. */
    public Inputs shift(double shift) {
      this.shift = shift;
      return this;
    }

    /** The value of {@code steps}, or null. */
    public Integer steps() {
      return steps;
    }

    /** Sets {@code steps}. */
    public Inputs steps(int steps) {
      this.steps = steps;
      return this;
    }

    /** The value of {@code thinking}, or null. */
    public Boolean thinking() {
      return thinking;
    }

    /** Sets {@code thinking}. */
    public Inputs thinking(boolean thinking) {
      this.thinking = thinking;
      return this;
    }

    /** The value of {@code timesignature}, or null. */
    public String timesignature() {
      return timesignature;
    }

    /** Sets {@code timesignature}. */
    public Inputs timesignature(String timesignature) {
      this.timesignature = timesignature;
      return this;
    }
  }

  /** The components of {@code ace_step/audio.generate}; null takes the default. */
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

  /** The result of {@code ace_step/audio.generate}. */
  public static final class Result {
    private final GGenAudio audio;
    private final AceStepAudioGenerate request;

    Result(GGenAudio audio, AceStepAudioGenerate request) {
      this.audio = audio;
      this.request = request;
    }

    /** The output {@code audio}. */
    public GGenAudio audio() {
      return audio;
    }

    /** The request as run, with defaults and the seed filled in. */
    public AceStepAudioGenerate request() {
      return request;
    }
  }
}
