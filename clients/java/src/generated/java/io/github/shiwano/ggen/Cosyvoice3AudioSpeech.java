// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/** A request of {@code cosyvoice3/audio.speech}. */
public final class Cosyvoice3AudioSpeech extends GGenRequest<Cosyvoice3AudioSpeech.Result> {
  private Inputs inputs = new Inputs();
  private GGenAudioFormats formats;
  private Components components;

  /** An empty request. */
  public Cosyvoice3AudioSpeech() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public Cosyvoice3AudioSpeech inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenAudioFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public Cosyvoice3AudioSpeech formats(GGenAudioFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public Cosyvoice3AudioSpeech components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("cosyvoice3/audio.speech", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "audio"),
        Json.convert(result.request(), Cosyvoice3AudioSpeech.class));
  }

  /** The inputs of {@code cosyvoice3/audio.speech}; null takes the default. */
  public static final class Inputs {
    private String instruct;
    private String prompt;
    private List<GGenVoiceReference> references;
    private Long seed;
    private Double speed;
    private Integer steps;
    private Integer topK;

    /** No values. */
    public Inputs() {}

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

    /** The value of {@code seed}, or null. */
    public Long seed() {
      return seed;
    }

    /** Sets {@code seed}. */
    public Inputs seed(long seed) {
      this.seed = seed;
      return this;
    }

    /** The value of {@code speed}, or null. */
    public Double speed() {
      return speed;
    }

    /** Sets {@code speed}. */
    public Inputs speed(double speed) {
      this.speed = speed;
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

    /** The value of {@code topK}, or null. */
    public Integer topK() {
      return topK;
    }

    /** Sets {@code topK}. */
    public Inputs topK(int topK) {
      this.topK = topK;
      return this;
    }
  }

  /** The components of {@code cosyvoice3/audio.speech}; null takes the default. */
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

  /** The result of {@code cosyvoice3/audio.speech}. */
  public static final class Result {
    private final GGenAudio audio;
    private final Cosyvoice3AudioSpeech request;

    Result(GGenAudio audio, Cosyvoice3AudioSpeech request) {
      this.audio = audio;
      this.request = request;
    }

    /** The output {@code audio}. */
    public GGenAudio audio() {
      return audio;
    }

    /** The request as run, with defaults and the seed filled in. */
    public Cosyvoice3AudioSpeech request() {
      return request;
    }
  }
}
