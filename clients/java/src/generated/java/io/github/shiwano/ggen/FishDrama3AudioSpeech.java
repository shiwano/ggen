// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/** A request of {@code fish_drama3/audio.speech}. */
public final class FishDrama3AudioSpeech extends GGenRequest<FishDrama3AudioSpeech.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenAudioFormats formats;
  private Components components;

  /** An empty request. */
  public FishDrama3AudioSpeech() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public FishDrama3AudioSpeech inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public FishDrama3AudioSpeech params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenAudioFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public FishDrama3AudioSpeech formats(GGenAudioFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public FishDrama3AudioSpeech components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("fish_drama3/audio.speech", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "audio"),
        Json.convert(result.request(), FishDrama3AudioSpeech.class));
  }

  /** The inputs of {@code fish_drama3/audio.speech}. */
  public static final class Inputs {
    private List<GGenTake> previousTakes;
    private String prompt;
    private List<GGenVoiceReference> references;

    /** No values. */
    public Inputs() {}

    /** The value of {@code previousTakes}, or null. */
    public List<GGenTake> previousTakes() {
      return previousTakes;
    }

    /** Sets {@code previousTakes}. */
    public Inputs previousTakes(List<GGenTake> previousTakes) {
      this.previousTakes = previousTakes;
      return this;
    }

    /** Sets {@code previousTakes}. */
    public Inputs previousTakes(GGenTake... previousTakes) {
      this.previousTakes = List.of(previousTakes);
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
  }

  /** The params of {@code fish_drama3/audio.speech}; null takes the default. */
  public static final class Params {
    private Integer maxFrames;
    private Long seed;
    private Boolean shortenLongPauses;
    private Double temperature;
    private Integer topK;
    private Double topP;

    /** No values. */
    public Params() {}

    /** The value of {@code maxFrames}, or null. */
    public Integer maxFrames() {
      return maxFrames;
    }

    /** Sets {@code maxFrames}. */
    public Params maxFrames(int maxFrames) {
      this.maxFrames = maxFrames;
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

    /** The value of {@code shortenLongPauses}, or null. */
    public Boolean shortenLongPauses() {
      return shortenLongPauses;
    }

    /** Sets {@code shortenLongPauses}. */
    public Params shortenLongPauses(boolean shortenLongPauses) {
      this.shortenLongPauses = shortenLongPauses;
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

  /** The components of {@code fish_drama3/audio.speech}; null takes the default. */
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

  /** The result of {@code fish_drama3/audio.speech}. */
  public static final class Result {
    private final GGenAudio audio;
    private final FishDrama3AudioSpeech request;

    Result(GGenAudio audio, FishDrama3AudioSpeech request) {
      this.audio = audio;
      this.request = request;
    }

    /** The output {@code audio}. */
    public GGenAudio audio() {
      return audio;
    }

    /** The request as run, with defaults and the seed filled in. */
    public FishDrama3AudioSpeech request() {
      return request;
    }
  }
}
