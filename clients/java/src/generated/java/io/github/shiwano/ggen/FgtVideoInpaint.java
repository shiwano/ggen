// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/** A request of {@code fgt/video.inpaint}. */
public final class FgtVideoInpaint extends GGenRequest<FgtVideoInpaint.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenVideoFormats formats;
  private Components components;

  /** An empty request. */
  public FgtVideoInpaint() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public FgtVideoInpaint inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public FgtVideoInpaint params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenVideoFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public FgtVideoInpaint formats(GGenVideoFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public FgtVideoInpaint components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("fgt/video.inpaint", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "audio"),
        result.take(GGenImages.class, "frames"),
        result.take(GGenImage.class, "image"),
        result.take(GGenVideo.class, "video"),
        Json.convert(result.request(), FgtVideoInpaint.class));
  }

  /** The inputs of {@code fgt/video.inpaint}. */
  public static final class Inputs {
    private List<GGenVideoInput> masks;
    private List<GGenVideoInput> videos;

    /** No values. */
    public Inputs() {}

    /** The value of {@code masks}, or null. */
    public List<GGenVideoInput> masks() {
      return masks;
    }

    /** Sets {@code masks}. */
    public Inputs masks(List<GGenVideoInput> masks) {
      this.masks = masks;
      return this;
    }

    /** Sets {@code masks}. */
    public Inputs masks(GGenVideoInput... masks) {
      this.masks = List.of(masks);
      return this;
    }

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

  /** The params of {@code fgt/video.inpaint}; null takes the default. */
  public static final class Params {
    private Integer maskGrow;
    private List<Integer> trackIds;

    /** No values. */
    public Params() {}

    /** The value of {@code maskGrow}, or null. */
    public Integer maskGrow() {
      return maskGrow;
    }

    /** Sets {@code maskGrow}. */
    public Params maskGrow(int maskGrow) {
      this.maskGrow = maskGrow;
      return this;
    }

    /** The value of {@code trackIds}, or null. */
    public List<Integer> trackIds() {
      return trackIds;
    }

    /** Sets {@code trackIds}. */
    public Params trackIds(List<Integer> trackIds) {
      this.trackIds = trackIds;
      return this;
    }

    /** Sets {@code trackIds}. */
    public Params trackIds(Integer... trackIds) {
      this.trackIds = List.of(trackIds);
      return this;
    }
  }

  /** The components of {@code fgt/video.inpaint}; null takes the default. */
  public static final class Components {
    private GGenComponent flowModel;
    private GGenComponent model;

    /** No components. */
    public Components() {}

    /** The value of {@code flowModel}, or null. */
    public GGenComponent flowModel() {
      return flowModel;
    }

    /** Sets {@code flowModel}. */
    public Components flowModel(GGenComponent flowModel) {
      this.flowModel = flowModel;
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

  /** The result of {@code fgt/video.inpaint}. Only the outputs of its formats are set. */
  public static final class Result {
    private final GGenAudio audio;
    private final GGenImages frames;
    private final GGenImage image;
    private final GGenVideo video;
    private final FgtVideoInpaint request;

    Result(
        GGenAudio audio,
        GGenImages frames,
        GGenImage image,
        GGenVideo video,
        FgtVideoInpaint request) {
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
    public FgtVideoInpaint request() {
      return request;
    }
  }
}
