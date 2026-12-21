// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code sam2_1/image.segment}. */
public final class Sam21ImageSegment extends GGenRequest<Sam21ImageSegment.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenImageFormats formats;
  private Components components;

  /** An empty request. */
  public Sam21ImageSegment() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public Sam21ImageSegment inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public Sam21ImageSegment params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenImageFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public Sam21ImageSegment formats(GGenImageFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public Sam21ImageSegment components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("sam2_1/image.segment", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenImage.class, "mask"),
        Json.convert(result.request(), Sam21ImageSegment.class));
  }

  /** The inputs of {@code sam2_1/image.segment}. */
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

  /** The params of {@code sam2_1/image.segment}; null takes the default. */
  public static final class Params {
    private GGenBox box;
    private List<GGenPoint> points;

    /** No values. */
    public Params() {}

    /** The value of {@code box}, or null. */
    public GGenBox box() {
      return box;
    }

    /** Sets {@code box}. */
    public Params box(GGenBox box) {
      this.box = box;
      return this;
    }

    /** The value of {@code points}, or null. */
    public List<GGenPoint> points() {
      return points;
    }

    /** Sets {@code points}. */
    public Params points(List<GGenPoint> points) {
      this.points = points;
      return this;
    }

    /** Sets {@code points}. */
    public Params points(GGenPoint... points) {
      this.points = List.of(points);
      return this;
    }
  }

  /** The components of {@code sam2_1/image.segment}; null takes the default. */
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

  /** The result of {@code sam2_1/image.segment}. */
  public static final class Result {
    private final GGenImage mask;
    private final Sam21ImageSegment request;

    Result(GGenImage mask, Sam21ImageSegment request) {
      this.mask = mask;
      this.request = request;
    }

    /** The output {@code mask}. */
    public GGenImage mask() {
      return mask;
    }

    /** The request as run, with defaults and the seed filled in. */
    public Sam21ImageSegment request() {
      return request;
    }
  }
}
