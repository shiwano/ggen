// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code qwen3_tts/audio.speech}. */
public final class Qwen3TtsAudioSpeech extends GGenRequest<Qwen3TtsAudioSpeech.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenAudioFormats formats;
  private Components components;

  /** An empty request. */
  public Qwen3TtsAudioSpeech() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public Qwen3TtsAudioSpeech inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public Qwen3TtsAudioSpeech params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenAudioFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public Qwen3TtsAudioSpeech formats(GGenAudioFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public Qwen3TtsAudioSpeech components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("qwen3_tts/audio.speech", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "audio"),
        Json.convert(result.request(), Qwen3TtsAudioSpeech.class));
  }

  /** The inputs of {@code qwen3_tts/audio.speech}. */
  public static final class Inputs {
    private List<GGenMedia> audios;
    private String prompt;
    private String referenceText;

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

    /** The value of {@code referenceText}, or null. */
    public String referenceText() {
      return referenceText;
    }

    /** Sets {@code referenceText}. */
    public Inputs referenceText(String referenceText) {
      this.referenceText = referenceText;
      return this;
    }
  }

  /** The params of {@code qwen3_tts/audio.speech}; null takes the default. */
  public static final class Params {
    private String language;
    private Integer maxTokens;
    private Double repetitionPenalty;
    private Long seed;
    private Double subtalkerTemperature;
    private Integer subtalkerTopK;
    private Double subtalkerTopP;
    private Double temperature;
    private Integer topK;
    private Double topP;

    /** No values. */
    public Params() {}

    /** The value of {@code language}, or null. */
    public String language() {
      return language;
    }

    /** Sets {@code language}. */
    public Params language(String language) {
      this.language = language;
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

    /** The value of {@code repetitionPenalty}, or null. */
    public Double repetitionPenalty() {
      return repetitionPenalty;
    }

    /** Sets {@code repetitionPenalty}. */
    public Params repetitionPenalty(double repetitionPenalty) {
      this.repetitionPenalty = repetitionPenalty;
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

    /** The value of {@code subtalkerTemperature}, or null. */
    public Double subtalkerTemperature() {
      return subtalkerTemperature;
    }

    /** Sets {@code subtalkerTemperature}. */
    public Params subtalkerTemperature(double subtalkerTemperature) {
      this.subtalkerTemperature = subtalkerTemperature;
      return this;
    }

    /** The value of {@code subtalkerTopK}, or null. */
    public Integer subtalkerTopK() {
      return subtalkerTopK;
    }

    /** Sets {@code subtalkerTopK}. */
    public Params subtalkerTopK(int subtalkerTopK) {
      this.subtalkerTopK = subtalkerTopK;
      return this;
    }

    /** The value of {@code subtalkerTopP}, or null. */
    public Double subtalkerTopP() {
      return subtalkerTopP;
    }

    /** Sets {@code subtalkerTopP}. */
    public Params subtalkerTopP(double subtalkerTopP) {
      this.subtalkerTopP = subtalkerTopP;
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

  /** The components of {@code qwen3_tts/audio.speech}; null takes the default. */
  public static final class Components {
    private GGenComponent asr;
    private GGenComponent model;

    /** No components. */
    public Components() {}

    /** The value of {@code asr}, or null. */
    public GGenComponent asr() {
      return asr;
    }

    /** Sets {@code asr}. */
    public Components asr(GGenComponent asr) {
      this.asr = asr;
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
  }

  /** The result of {@code qwen3_tts/audio.speech}. */
  public static final class Result {
    private final GGenAudio audio;
    private final Qwen3TtsAudioSpeech request;

    Result(GGenAudio audio, Qwen3TtsAudioSpeech request) {
      this.audio = audio;
      this.request = request;
    }

    /** The output {@code audio}. */
    public GGenAudio audio() {
      return audio;
    }

    /** The request as run, with defaults and the seed filled in. */
    public Qwen3TtsAudioSpeech request() {
      return request;
    }
  }
}
