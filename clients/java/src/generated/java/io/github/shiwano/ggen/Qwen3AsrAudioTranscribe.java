// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code qwen3_asr/audio.transcribe}. */
public final class Qwen3AsrAudioTranscribe extends GGenRequest<Qwen3AsrAudioTranscribe.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private Components components;

  /** An empty request. */
  public Qwen3AsrAudioTranscribe() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public Qwen3AsrAudioTranscribe inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public Qwen3AsrAudioTranscribe params(Params params) {
    this.params = params;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public Qwen3AsrAudioTranscribe components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("qwen3_asr/audio.transcribe", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenTranscript.class, "transcript"),
        Json.convert(result.request(), Qwen3AsrAudioTranscribe.class));
  }

  /** The inputs of {@code qwen3_asr/audio.transcribe}. */
  public static final class Inputs {
    private List<GGenMedia> audios;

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
  }

  /** The params of {@code qwen3_asr/audio.transcribe}; null takes the default. */
  public static final class Params {
    private String language;
    private Integer maxTokens;
    private Boolean timestamps;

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

    /** The value of {@code timestamps}, or null. */
    public Boolean timestamps() {
      return timestamps;
    }

    /** Sets {@code timestamps}. */
    public Params timestamps(boolean timestamps) {
      this.timestamps = timestamps;
      return this;
    }
  }

  /** The components of {@code qwen3_asr/audio.transcribe}; null takes the default. */
  public static final class Components {
    private GGenComponent aligner;
    private GGenComponent model;

    /** No components. */
    public Components() {}

    /** The value of {@code aligner}, or null. */
    public GGenComponent aligner() {
      return aligner;
    }

    /** Sets {@code aligner}. */
    public Components aligner(GGenComponent aligner) {
      this.aligner = aligner;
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

  /** The result of {@code qwen3_asr/audio.transcribe}. */
  public static final class Result {
    private final GGenTranscript transcript;
    private final Qwen3AsrAudioTranscribe request;

    Result(GGenTranscript transcript, Qwen3AsrAudioTranscribe request) {
      this.transcript = transcript;
      this.request = request;
    }

    /** The output {@code transcript}. */
    public GGenTranscript transcript() {
      return transcript;
    }

    /** The request as run, with defaults and the seed filled in. */
    public Qwen3AsrAudioTranscribe request() {
      return request;
    }
  }
}
