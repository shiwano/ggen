// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code zonos2/audio.speech}. */
public final class Zonos2AudioSpeech extends GGenRequest<Zonos2AudioSpeech.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenAudioFormats formats;
  private Components components;

  /** An empty request. */
  public Zonos2AudioSpeech() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public Zonos2AudioSpeech inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public Zonos2AudioSpeech params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenAudioFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public Zonos2AudioSpeech formats(GGenAudioFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public Zonos2AudioSpeech components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("zonos2/audio.speech", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "audio"),
        Json.convert(result.request(), Zonos2AudioSpeech.class));
  }

  /** The inputs of {@code zonos2/audio.speech}. */
  public static final class Inputs {
    private List<GGenMedia> audios;
    private String prompt;

    /** No values. */
    public Inputs() {}

    /** The value of {@code audios}, or null. */
    public List<GGenMedia> audios() {
      return audios;
    }

    /** Sets {@code audios}. */
    public Inputs audios(List<GGenMedia> audios) {
      this.audios = audios;
      return this;
    }

    /** Sets {@code audios}. */
    public Inputs audios(GGenMedia... audios) {
      this.audios = List.of(audios);
      return this;
    }

    /** Sets {@code audios} to the files at {@code paths}. */
    public Inputs audios(String... paths) {
      this.audios = Stream.of(paths).map(GGenInputs::media).toList();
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

  /** The params of {@code zonos2/audio.speech}; null takes the default. */
  public static final class Params {
    private Boolean accurateMode;
    private Boolean cleanSpeakerBackground;
    private Integer maxTokens;
    private Double minP;
    private Integer repetitionCodebooks;
    private Double repetitionPenalty;
    private Integer repetitionWindow;
    private Long seed;
    private Integer speakingRateBucket;
    private Double temperature;
    private Integer topK;
    private Double topP;

    /** No values. */
    public Params() {}

    /** The value of {@code accurateMode}, or null. */
    public Boolean accurateMode() {
      return accurateMode;
    }

    /** Sets {@code accurateMode}. */
    public Params accurateMode(boolean accurateMode) {
      this.accurateMode = accurateMode;
      return this;
    }

    /** The value of {@code cleanSpeakerBackground}, or null. */
    public Boolean cleanSpeakerBackground() {
      return cleanSpeakerBackground;
    }

    /** Sets {@code cleanSpeakerBackground}. */
    public Params cleanSpeakerBackground(boolean cleanSpeakerBackground) {
      this.cleanSpeakerBackground = cleanSpeakerBackground;
      return this;
    }

    /** The value of {@code maxTokens}, or null. */
    public Integer maxTokens() {
      return maxTokens;
    }

    /** Sets {@code maxTokens}. */
    public Params maxTokens(int maxTokens) {
      this.maxTokens = maxTokens;
      return this;
    }

    /** The value of {@code minP}, or null. */
    public Double minP() {
      return minP;
    }

    /** Sets {@code minP}. */
    public Params minP(double minP) {
      this.minP = minP;
      return this;
    }

    /** The value of {@code repetitionCodebooks}, or null. */
    public Integer repetitionCodebooks() {
      return repetitionCodebooks;
    }

    /** Sets {@code repetitionCodebooks}. */
    public Params repetitionCodebooks(int repetitionCodebooks) {
      this.repetitionCodebooks = repetitionCodebooks;
      return this;
    }

    /** The value of {@code repetitionPenalty}, or null. */
    public Double repetitionPenalty() {
      return repetitionPenalty;
    }

    /** Sets {@code repetitionPenalty}. */
    public Params repetitionPenalty(double repetitionPenalty) {
      this.repetitionPenalty = repetitionPenalty;
      return this;
    }

    /** The value of {@code repetitionWindow}, or null. */
    public Integer repetitionWindow() {
      return repetitionWindow;
    }

    /** Sets {@code repetitionWindow}. */
    public Params repetitionWindow(int repetitionWindow) {
      this.repetitionWindow = repetitionWindow;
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

    /** The value of {@code speakingRateBucket}, or null. */
    public Integer speakingRateBucket() {
      return speakingRateBucket;
    }

    /** Sets {@code speakingRateBucket}. */
    public Params speakingRateBucket(int speakingRateBucket) {
      this.speakingRateBucket = speakingRateBucket;
      return this;
    }

    /** The value of {@code temperature}, or null. */
    public Double temperature() {
      return temperature;
    }

    /** Sets {@code temperature}. */
    public Params temperature(double temperature) {
      this.temperature = temperature;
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

    /** The value of {@code topP}, or null. */
    public Double topP() {
      return topP;
    }

    /** Sets {@code topP}. */
    public Params topP(double topP) {
      this.topP = topP;
      return this;
    }
  }

  /** The components of {@code zonos2/audio.speech}; null takes the default. */
  public static final class Components {
    private GGenComponent dac;
    private GGenComponent model;
    private GGenComponent speakerEncoder;

    /** No components. */
    public Components() {}

    /** The value of {@code dac}, or null. */
    public GGenComponent dac() {
      return dac;
    }

    /** Sets {@code dac}. */
    public Components dac(GGenComponent dac) {
      this.dac = dac;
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

    /** The value of {@code speakerEncoder}, or null. */
    public GGenComponent speakerEncoder() {
      return speakerEncoder;
    }

    /** Sets {@code speakerEncoder}. */
    public Components speakerEncoder(GGenComponent speakerEncoder) {
      this.speakerEncoder = speakerEncoder;
      return this;
    }
  }

  /** The result of {@code zonos2/audio.speech}. */
  public static final class Result {
    private final GGenAudio audio;
    private final Zonos2AudioSpeech request;

    Result(GGenAudio audio, Zonos2AudioSpeech request) {
      this.audio = audio;
      this.request = request;
    }

    /** The output {@code audio}. */
    public GGenAudio audio() {
      return audio;
    }

    /** The request as run, with defaults and the seed filled in. */
    public Zonos2AudioSpeech request() {
      return request;
    }
  }
}
