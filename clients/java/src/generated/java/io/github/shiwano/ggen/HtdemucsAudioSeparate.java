// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code htdemucs/audio.separate}. */
public final class HtdemucsAudioSeparate extends GGenRequest<HtdemucsAudioSeparate.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenAudioFormats formats;
  private Components components;

  /** An empty request. */
  public HtdemucsAudioSeparate() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public HtdemucsAudioSeparate inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public HtdemucsAudioSeparate params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenAudioFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public HtdemucsAudioSeparate formats(GGenAudioFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public HtdemucsAudioSeparate components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("htdemucs/audio.separate", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "bass"),
        result.take(GGenAudio.class, "drums"),
        result.take(GGenAudio.class, "other"),
        result.take(GGenAudio.class, "vocals"),
        Json.convert(result.request(), HtdemucsAudioSeparate.class));
  }

  /** The inputs of {@code htdemucs/audio.separate}. */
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

  /** The params of {@code htdemucs/audio.separate}; null takes the default. */
  public static final class Params {

    /** No values. */
    public Params() {}
  }

  /** The components of {@code htdemucs/audio.separate}; null takes the default. */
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

  /** The result of {@code htdemucs/audio.separate}. */
  public static final class Result {
    private final GGenAudio bass;
    private final GGenAudio drums;
    private final GGenAudio other;
    private final GGenAudio vocals;
    private final HtdemucsAudioSeparate request;

    Result(
        GGenAudio bass,
        GGenAudio drums,
        GGenAudio other,
        GGenAudio vocals,
        HtdemucsAudioSeparate request) {
      this.bass = bass;
      this.drums = drums;
      this.other = other;
      this.vocals = vocals;
      this.request = request;
    }

    /** The output {@code bass}. */
    public GGenAudio bass() {
      return bass;
    }

    /** The output {@code drums}. */
    public GGenAudio drums() {
      return drums;
    }

    /** The output {@code other}. */
    public GGenAudio other() {
      return other;
    }

    /** The output {@code vocals}. */
    public GGenAudio vocals() {
      return vocals;
    }

    /** The request as run, with defaults and the seed filled in. */
    public HtdemucsAudioSeparate request() {
      return request;
    }
  }
}
