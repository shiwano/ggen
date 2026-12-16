// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code voxcpm2/audio.speech}. */
public final class Voxcpm2AudioSpeech extends GGenRequest<Voxcpm2AudioSpeech.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenAudioFormats formats;
  private Components components;

  /** An empty request. */
  public Voxcpm2AudioSpeech() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public Voxcpm2AudioSpeech inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public Voxcpm2AudioSpeech params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenAudioFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public Voxcpm2AudioSpeech formats(GGenAudioFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public Voxcpm2AudioSpeech components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("voxcpm2/audio.speech", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "audio"),
        Json.convert(result.request(), Voxcpm2AudioSpeech.class));
  }

  /** The inputs of {@code voxcpm2/audio.speech}. */
  public static final class Inputs {
    private List<GGenMedia> audios;
    private String instruct;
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

  /** The params of {@code voxcpm2/audio.speech}; null takes the default. */
  public static final class Params {
    private Double cfgScale;
    private Integer maxTokens;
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

    /** The value of {@code maxTokens}, or null. */
    public Integer maxTokens() {
      return maxTokens;
    }

    /** Sets {@code maxTokens}. */
    public Params maxTokens(int maxTokens) {
      this.maxTokens = maxTokens;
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

  /** The components of {@code voxcpm2/audio.speech}; null takes the default. */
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

  /** The result of {@code voxcpm2/audio.speech}. */
  public static final class Result {
    private final GGenAudio audio;
    private final Voxcpm2AudioSpeech request;

    Result(GGenAudio audio, Voxcpm2AudioSpeech request) {
      this.audio = audio;
      this.request = request;
    }

    /** The output {@code audio}. */
    public GGenAudio audio() {
      return audio;
    }

    /** The request as run, with defaults and the seed filled in. */
    public Voxcpm2AudioSpeech request() {
      return request;
    }
  }
}
