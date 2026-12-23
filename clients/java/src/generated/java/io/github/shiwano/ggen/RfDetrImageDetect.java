// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code rf_detr/image.detect}. */
public final class RfDetrImageDetect extends GGenRequest<RfDetrImageDetect.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private Components components;

  /** An empty request. */
  public RfDetrImageDetect() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public RfDetrImageDetect inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public RfDetrImageDetect params(Params params) {
    this.params = params;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public RfDetrImageDetect components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("rf_detr/image.detect", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenDetections.class, "detections"),
        Json.convert(result.request(), RfDetrImageDetect.class));
  }

  /** The inputs of {@code rf_detr/image.detect}. */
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

  /** The params of {@code rf_detr/image.detect}; null takes the default. */
  public static final class Params {
    private Double scoreThreshold;

    /** No values. */
    public Params() {}

    /** The value of {@code scoreThreshold}, or null. */
    public Double scoreThreshold() {
      return scoreThreshold;
    }

    /** Sets {@code scoreThreshold}. */
    public Params scoreThreshold(double scoreThreshold) {
      this.scoreThreshold = scoreThreshold;
      return this;
    }
  }

  /** The components of {@code rf_detr/image.detect}; null takes the default. */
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

  /** The result of {@code rf_detr/image.detect}. */
  public static final class Result {
    private final GGenDetections detections;
    private final RfDetrImageDetect request;

    Result(GGenDetections detections, RfDetrImageDetect request) {
      this.detections = detections;
      this.request = request;
    }

    /** The output {@code detections}. */
    public GGenDetections detections() {
      return detections;
    }

    /** The request as run, with defaults and the seed filled in. */
    public RfDetrImageDetect request() {
      return request;
    }
  }
}
