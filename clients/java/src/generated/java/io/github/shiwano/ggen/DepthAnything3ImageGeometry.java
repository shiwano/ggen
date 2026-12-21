// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code depth_anything3/image.geometry}. */
public final class DepthAnything3ImageGeometry
    extends GGenRequest<DepthAnything3ImageGeometry.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private Components components;

  /** An empty request. */
  public DepthAnything3ImageGeometry() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public DepthAnything3ImageGeometry inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public DepthAnything3ImageGeometry params(Params params) {
    this.params = params;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public DepthAnything3ImageGeometry components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("depth_anything3/image.geometry", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenRaster.class, "confidence"),
        result.take(GGenRaster.class, "depth"),
        result.take(GGenIntrinsics.class, "intrinsics"),
        result.take(GGenRaster.class, "points"),
        Json.convert(result.request(), DepthAnything3ImageGeometry.class));
  }

  /** The inputs of {@code depth_anything3/image.geometry}. */
  public static final class Inputs {
    private List<GGenMedia> images;

    /** No values. */
    public Inputs() {}

    /** The value of {@code images}, or null. */
    public List<GGenMedia> images() {
      return images;
    }

    /** Sets {@code images}. */
    public Inputs images(List<GGenMedia> images) {
      this.images = images;
      return this;
    }

    /** Sets {@code images}. */
    public Inputs images(GGenMedia... images) {
      this.images = List.of(images);
      return this;
    }

    /** Sets {@code images} to the files at {@code paths}. */
    public Inputs images(String... paths) {
      this.images = Stream.of(paths).map(GGenInputs::media).toList();
      return this;
    }
  }

  /** The params of {@code depth_anything3/image.geometry}; null takes the default. */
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

  /** The components of {@code depth_anything3/image.geometry}; null takes the default. */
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

  /** The result of {@code depth_anything3/image.geometry}. */
  public static final class Result {
    private final GGenRaster confidence;
    private final GGenRaster depth;
    private final GGenIntrinsics intrinsics;
    private final GGenRaster points;
    private final DepthAnything3ImageGeometry request;

    Result(
        GGenRaster confidence,
        GGenRaster depth,
        GGenIntrinsics intrinsics,
        GGenRaster points,
        DepthAnything3ImageGeometry request) {
      this.confidence = confidence;
      this.depth = depth;
      this.intrinsics = intrinsics;
      this.points = points;
      this.request = request;
    }

    /** The output {@code confidence}. */
    public GGenRaster confidence() {
      return confidence;
    }

    /** The output {@code depth}. */
    public GGenRaster depth() {
      return depth;
    }

    /** The output {@code intrinsics}. */
    public GGenIntrinsics intrinsics() {
      return intrinsics;
    }

    /** The output {@code points}. */
    public GGenRaster points() {
      return points;
    }

    /** The request as run, with defaults and the seed filled in. */
    public DepthAnything3ImageGeometry request() {
      return request;
    }
  }
}
