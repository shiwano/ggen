// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code irodori_tts/audio.speech}. */
public final class IrodoriTtsAudioSpeech extends GGenRequest<IrodoriTtsAudioSpeech.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenAudioFormats formats;
  private Components components;

  /** An empty request. */
  public IrodoriTtsAudioSpeech() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public IrodoriTtsAudioSpeech inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public IrodoriTtsAudioSpeech params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenAudioFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public IrodoriTtsAudioSpeech formats(GGenAudioFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public IrodoriTtsAudioSpeech components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("irodori_tts/audio.speech", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "audio"),
        Json.convert(result.request(), IrodoriTtsAudioSpeech.class));
  }

  /** The inputs of {@code irodori_tts/audio.speech}. */
  public static final class Inputs {
    private List<GGenMedia> audios;
    private String instruct;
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

    /** The value of {@code instruct}, or null. */
    public String instruct() {
      return instruct;
    }

    /** Sets {@code instruct}. */
    public Inputs instruct(String instruct) {
      this.instruct = instruct;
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

  /** The params of {@code irodori_tts/audio.speech}; null takes the default. */
  public static final class Params {
    private Double captionCfgScale;
    private Double cfgMaxT;
    private Double cfgMinT;
    private String cfgMode;
    private Double duration;
    private Double durationScale;
    private String scheduler;
    private Long seed;
    private Double speakerCfgScale;
    private Integer steps;
    private Double swayCoefficient;
    private Double textCfgScale;

    /** No values. */
    public Params() {}

    /** The value of {@code captionCfgScale}, or null. */
    public Double captionCfgScale() {
      return captionCfgScale;
    }

    /** Sets {@code captionCfgScale}. */
    public Params captionCfgScale(double captionCfgScale) {
      this.captionCfgScale = captionCfgScale;
      return this;
    }

    /** The value of {@code cfgMaxT}, or null. */
    public Double cfgMaxT() {
      return cfgMaxT;
    }

    /** Sets {@code cfgMaxT}. */
    public Params cfgMaxT(double cfgMaxT) {
      this.cfgMaxT = cfgMaxT;
      return this;
    }

    /** The value of {@code cfgMinT}, or null. */
    public Double cfgMinT() {
      return cfgMinT;
    }

    /** Sets {@code cfgMinT}. */
    public Params cfgMinT(double cfgMinT) {
      this.cfgMinT = cfgMinT;
      return this;
    }

    /** The value of {@code cfgMode}, or null. */
    public String cfgMode() {
      return cfgMode;
    }

    /** Sets {@code cfgMode}. */
    public Params cfgMode(String cfgMode) {
      this.cfgMode = cfgMode;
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

    /** The value of {@code durationScale}, or null. */
    public Double durationScale() {
      return durationScale;
    }

    /** Sets {@code durationScale}. */
    public Params durationScale(double durationScale) {
      this.durationScale = durationScale;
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

    /** The value of {@code speakerCfgScale}, or null. */
    public Double speakerCfgScale() {
      return speakerCfgScale;
    }

    /** Sets {@code speakerCfgScale}. */
    public Params speakerCfgScale(double speakerCfgScale) {
      this.speakerCfgScale = speakerCfgScale;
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

    /** The value of {@code swayCoefficient}, or null. */
    public Double swayCoefficient() {
      return swayCoefficient;
    }

    /** Sets {@code swayCoefficient}. */
    public Params swayCoefficient(double swayCoefficient) {
      this.swayCoefficient = swayCoefficient;
      return this;
    }

    /** The value of {@code textCfgScale}, or null. */
    public Double textCfgScale() {
      return textCfgScale;
    }

    /** Sets {@code textCfgScale}. */
    public Params textCfgScale(double textCfgScale) {
      this.textCfgScale = textCfgScale;
      return this;
    }
  }

  /** The components of {@code irodori_tts/audio.speech}; null takes the default. */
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

  /** The result of {@code irodori_tts/audio.speech}. */
  public static final class Result {
    private final GGenAudio audio;
    private final IrodoriTtsAudioSpeech request;

    Result(GGenAudio audio, IrodoriTtsAudioSpeech request) {
      this.audio = audio;
      this.request = request;
    }

    /** The output {@code audio}. */
    public GGenAudio audio() {
      return audio;
    }

    /** The request as run, with defaults and the seed filled in. */
    public IrodoriTtsAudioSpeech request() {
      return request;
    }
  }
}
