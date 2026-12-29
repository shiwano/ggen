// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/** A request of {@code video_depth_anything:metric/video.geometry}. */
public final class VideoDepthAnythingMetricVideoGeometry
    extends GGenRequest<VideoDepthAnythingMetricVideoGeometry.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenVideoFormats formats;
  private Components components;

  /** An empty request. */
  public VideoDepthAnythingMetricVideoGeometry() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public VideoDepthAnythingMetricVideoGeometry inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public VideoDepthAnythingMetricVideoGeometry params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenVideoFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public VideoDepthAnythingMetricVideoGeometry formats(GGenVideoFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public VideoDepthAnythingMetricVideoGeometry components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("video_depth_anything:metric/video.geometry", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenRaster.class, "depth"),
        result.take(GGenImages.class, "frames"),
        result.take(GGenImage.class, "image"),
        result.take(GGenVideo.class, "video"),
        Json.convert(result.request(), VideoDepthAnythingMetricVideoGeometry.class));
  }

  /** The inputs of {@code video_depth_anything:metric/video.geometry}. */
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

  /** The params of {@code video_depth_anything:metric/video.geometry}; null takes the default. */
  public static final class Params {
    private Integer inputSize;

    /** No values. */
    public Params() {}

    /** The value of {@code inputSize}, or null. */
    public Integer inputSize() {
      return inputSize;
    }

    /** Sets {@code inputSize}. */
    public Params inputSize(int inputSize) {
      this.inputSize = inputSize;
      return this;
    }
  }

  /**
   * The components of {@code video_depth_anything:metric/video.geometry}; null takes the default.
   */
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

  /**
   * The result of {@code video_depth_anything:metric/video.geometry}. Only the outputs of its
   * formats are set.
   */
  public static final class Result {
    private final GGenRaster depth;
    private final GGenImages frames;
    private final GGenImage image;
    private final GGenVideo video;
    private final VideoDepthAnythingMetricVideoGeometry request;

    Result(
        GGenRaster depth,
        GGenImages frames,
        GGenImage image,
        GGenVideo video,
        VideoDepthAnythingMetricVideoGeometry request) {
      this.depth = depth;
      this.frames = frames;
      this.image = image;
      this.video = video;
      this.request = request;
    }

    /** The output {@code depth}, set with {@link GGenVideoFormats#raster}. */
    public GGenRaster depth() {
      return depth;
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
    public VideoDepthAnythingMetricVideoGeometry request() {
      return request;
    }
  }
}
