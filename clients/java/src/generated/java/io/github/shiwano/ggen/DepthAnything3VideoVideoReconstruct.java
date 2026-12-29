// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/** A request of {@code depth_anything3:video/video.reconstruct}. */
public final class DepthAnything3VideoVideoReconstruct
    extends GGenRequest<DepthAnything3VideoVideoReconstruct.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private Components components;

  /** An empty request. */
  public DepthAnything3VideoVideoReconstruct() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public DepthAnything3VideoVideoReconstruct inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public DepthAnything3VideoVideoReconstruct params(Params params) {
    this.params = params;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public DepthAnything3VideoVideoReconstruct components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("depth_anything3:video/video.reconstruct", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenCameras.class, "cameras"),
        result.take(GGenRaster.class, "depth"),
        result.take(GGenRaster.class, "points"),
        Json.convert(result.request(), DepthAnything3VideoVideoReconstruct.class));
  }

  /** The inputs of {@code depth_anything3:video/video.reconstruct}. */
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

  /** The params of {@code depth_anything3:video/video.reconstruct}; null takes the default. */
  public static final class Params {
    private Integer inputSize;
    private Integer window;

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

    /** The value of {@code window}, or null. */
    public Integer window() {
      return window;
    }

    /** Sets {@code window}. */
    public Params window(int window) {
      this.window = window;
      return this;
    }
  }

  /** The components of {@code depth_anything3:video/video.reconstruct}; null takes the default. */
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

  /** The result of {@code depth_anything3:video/video.reconstruct}. */
  public static final class Result {
    private final GGenCameras cameras;
    private final GGenRaster depth;
    private final GGenRaster points;
    private final DepthAnything3VideoVideoReconstruct request;

    Result(
        GGenCameras cameras,
        GGenRaster depth,
        GGenRaster points,
        DepthAnything3VideoVideoReconstruct request) {
      this.cameras = cameras;
      this.depth = depth;
      this.points = points;
      this.request = request;
    }

    /** The output {@code cameras}. */
    public GGenCameras cameras() {
      return cameras;
    }

    /** The output {@code depth}. */
    public GGenRaster depth() {
      return depth;
    }

    /** The output {@code points}. */
    public GGenRaster points() {
      return points;
    }

    /** The request as run, with defaults and the seed filled in. */
    public DepthAnything3VideoVideoReconstruct request() {
      return request;
    }
  }
}
