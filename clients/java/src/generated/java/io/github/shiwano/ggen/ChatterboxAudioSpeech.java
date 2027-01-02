// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/** A request of {@code chatterbox/audio.speech}. */
public final class ChatterboxAudioSpeech extends GGenRequest<ChatterboxAudioSpeech.Result> {
  private Inputs inputs = new Inputs();
  private GGenAudioFormats formats;
  private Components components;

  /** An empty request. */
  public ChatterboxAudioSpeech() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public ChatterboxAudioSpeech inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenAudioFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public ChatterboxAudioSpeech formats(GGenAudioFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public ChatterboxAudioSpeech components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("chatterbox/audio.speech", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "audio"),
        Json.convert(result.request(), ChatterboxAudioSpeech.class));
  }

  /** The inputs of {@code chatterbox/audio.speech}; null takes the default. */
  public static final class Inputs {
    private Double cfgScale;
    private Double exaggeration;
    private Double flowCfgScale;
    private String language;
    private Integer maxTokens;
    private Double minP;
    private String prompt;
    private List<GGenVoiceReference> references;
    private Double repetitionPenalty;
    private Long seed;
    private Double temperature;
    private Double topP;

    /** No values. */
    public Inputs() {}

    /** The value of {@code cfgScale}, or null. */
    public Double cfgScale() {
      return cfgScale;
    }

    /** Sets {@code cfgScale}. */
    public Inputs cfgScale(double cfgScale) {
      this.cfgScale = cfgScale;
      return this;
    }

    /** The value of {@code exaggeration}, or null. */
    public Double exaggeration() {
      return exaggeration;
    }

    /** Sets {@code exaggeration}. */
    public Inputs exaggeration(double exaggeration) {
      this.exaggeration = exaggeration;
      return this;
    }

    /** The value of {@code flowCfgScale}, or null. */
    public Double flowCfgScale() {
      return flowCfgScale;
    }

    /** Sets {@code flowCfgScale}. */
    public Inputs flowCfgScale(double flowCfgScale) {
      this.flowCfgScale = flowCfgScale;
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

    /** The value of {@code maxTokens}, or null. */
    public Integer maxTokens() {
      return maxTokens;
    }

    /** Sets {@code maxTokens}. */
    public Inputs maxTokens(int maxTokens) {
      this.maxTokens = maxTokens;
      return this;
    }

    /** The value of {@code minP}, or null. */
    public Double minP() {
      return minP;
    }

    /** Sets {@code minP}. */
    public Inputs minP(double minP) {
      this.minP = minP;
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

    /** The value of {@code references}, or null. */
    public List<GGenVoiceReference> references() {
      return references;
    }

    /** Sets {@code references}. */
    public Inputs references(List<GGenVoiceReference> references) {
      this.references = references;
      return this;
    }

    /** Sets {@code references}. */
    public Inputs references(GGenVoiceReference... references) {
      this.references = List.of(references);
      return this;
    }

    /** The value of {@code repetitionPenalty}, or null. */
    public Double repetitionPenalty() {
      return repetitionPenalty;
    }

    /** Sets {@code repetitionPenalty}. */
    public Inputs repetitionPenalty(double repetitionPenalty) {
      this.repetitionPenalty = repetitionPenalty;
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

    /** The value of {@code temperature}, or null. */
    public Double temperature() {
      return temperature;
    }

    /** Sets {@code temperature}. */
    public Inputs temperature(double temperature) {
      this.temperature = temperature;
      return this;
    }

    /** The value of {@code topP}, or null. */
    public Double topP() {
      return topP;
    }

    /** Sets {@code topP}. */
    public Inputs topP(double topP) {
      this.topP = topP;
      return this;
    }
  }

  /** The components of {@code chatterbox/audio.speech}; null takes the default. */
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

  /** The result of {@code chatterbox/audio.speech}. */
  public static final class Result {
    private final GGenAudio audio;
    private final ChatterboxAudioSpeech request;

    Result(GGenAudio audio, ChatterboxAudioSpeech request) {
      this.audio = audio;
      this.request = request;
    }

    /** The output {@code audio}. */
    public GGenAudio audio() {
      return audio;
    }

    /** The request as run, with defaults and the seed filled in. */
    public ChatterboxAudioSpeech request() {
      return request;
    }
  }
}
