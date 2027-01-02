// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code chatterbox/audio.revoice}. */
public final class ChatterboxAudioRevoice extends GGenRequest<ChatterboxAudioRevoice.Result> {
  private Inputs inputs = new Inputs();
  private GGenAudioFormats formats;
  private Components components;

  /** An empty request. */
  public ChatterboxAudioRevoice() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public ChatterboxAudioRevoice inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenAudioFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public ChatterboxAudioRevoice formats(GGenAudioFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public ChatterboxAudioRevoice components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("chatterbox/audio.revoice", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "audio"),
        Json.convert(result.request(), ChatterboxAudioRevoice.class));
  }

  /** The inputs of {@code chatterbox/audio.revoice}; null takes the default. */
  public static final class Inputs {
    private List<GGenMedia> audios;
    private Double flowCfgScale;
    private List<GGenVoiceReference> references;
    private Long seed;
    private Integer steps;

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

    /** The value of {@code flowCfgScale}, or null. */
    public Double flowCfgScale() {
      return flowCfgScale;
    }

    /** Sets {@code flowCfgScale}. */
    public Inputs flowCfgScale(double flowCfgScale) {
      this.flowCfgScale = flowCfgScale;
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

    /** The value of {@code steps}, or null. */
    public Integer steps() {
      return steps;
    }

    /** Sets {@code steps}. */
    public Inputs steps(int steps) {
      this.steps = steps;
      return this;
    }
  }

  /** The components of {@code chatterbox/audio.revoice}; null takes the default. */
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

  /** The result of {@code chatterbox/audio.revoice}. */
  public static final class Result {
    private final GGenAudio audio;
    private final ChatterboxAudioRevoice request;

    Result(GGenAudio audio, ChatterboxAudioRevoice request) {
      this.audio = audio;
      this.request = request;
    }

    /** The output {@code audio}. */
    public GGenAudio audio() {
      return audio;
    }

    /** The request as run, with defaults and the seed filled in. */
    public ChatterboxAudioRevoice request() {
      return request;
    }
  }
}
