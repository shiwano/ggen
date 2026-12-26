// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/** A request of {@code rife/video.interpolate}. */
public final class RifeVideoInterpolate extends GGenRequest<RifeVideoInterpolate.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenVideoFormats formats;
  private Components components;

  /** An empty request. */
  public RifeVideoInterpolate() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public RifeVideoInterpolate inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public RifeVideoInterpolate params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenVideoFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public RifeVideoInterpolate formats(GGenVideoFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public RifeVideoInterpolate components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("rife/video.interpolate", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "audio"),
        result.take(GGenImages.class, "frames"),
        result.take(GGenImage.class, "image"),
        result.take(GGenVideo.class, "video"),
        Json.convert(result.request(), RifeVideoInterpolate.class));
  }

  /** The inputs of {@code rife/video.interpolate}. */
  public static final class Inputs {
    private List<GGenVideoInput> videos;

    /** No values. */
    public Inputs() {}

    /** The value of {@code videos}, or null. */
    public List<GGenVideoInput> videos() {
      return videos;
    }

    /** Sets {@code videos}. */
    public Inputs videos(List<GGenVideoInput> videos) {
      this.videos = videos;
      return this;
    }

    /** Sets {@code videos}. */
    public Inputs videos(GGenVideoInput... videos) {
      this.videos = List.of(videos);
      return this;
    }
  }

  /** The params of {@code rife/video.interpolate}; null takes the default. */
  public static final class Params {
    private List<Integer> cuts;

    /** No values. */
    public Params() {}

    /** The value of {@code cuts}, or null. */
    public List<Integer> cuts() {
      return cuts;
    }

    /** Sets {@code cuts}. */
    public Params cuts(List<Integer> cuts) {
      this.cuts = cuts;
      return this;
    }

    /** Sets {@code cuts}. */
    public Params cuts(Integer... cuts) {
      this.cuts = List.of(cuts);
      return this;
    }
  }

  /** The components of {@code rife/video.interpolate}; null takes the default. */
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

  /** The result of {@code rife/video.interpolate}. Only the outputs of its formats are set. */
  public static final class Result {
    private final GGenAudio audio;
    private final GGenImages frames;
    private final GGenImage image;
    private final GGenVideo video;
    private final RifeVideoInterpolate request;

    Result(
        GGenAudio audio,
        GGenImages frames,
        GGenImage image,
        GGenVideo video,
        RifeVideoInterpolate request) {
      this.audio = audio;
      this.frames = frames;
      this.image = image;
      this.video = video;
      this.request = request;
    }

    /** The output {@code audio}, set with {@link GGenVideoFormats#audio}. */
    public GGenAudio audio() {
      return audio;
    }

    /**
     * The output {@code frames}, set with {@link GGenVideoFormats#frames}, or {@link
     * GGenVideoFormats#images}.
     */
    public GGenImages frames() {
      return frames;
    }

    /** The output {@code image}, set with {@link GGenVideoFormats#image}. */
    public GGenImage image() {
      return image;
    }

    /**
     * The output {@code video}, set with {@link GGenVideoFormats#video}, the default, or {@link
     * GGenVideoFormats#frames}.
     */
    public GGenVideo video() {
      return video;
    }

    /** The request as run, with defaults and the seed filled in. */
    public RifeVideoInterpolate request() {
      return request;
    }
  }
}
