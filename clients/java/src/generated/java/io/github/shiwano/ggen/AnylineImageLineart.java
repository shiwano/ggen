// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code anyline/image.lineart}. */
public final class AnylineImageLineart extends GGenRequest<AnylineImageLineart.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenImageFormats formats;
  private Components components;

  /** An empty request. */
  public AnylineImageLineart() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public AnylineImageLineart inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public AnylineImageLineart params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenImageFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public AnylineImageLineart formats(GGenImageFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public AnylineImageLineart components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("anyline/image.lineart", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenImage.class, "image"),
        Json.convert(result.request(), AnylineImageLineart.class));
  }

  /** The inputs of {@code anyline/image.lineart}. */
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

  /** The params of {@code anyline/image.lineart}; null takes the default. */
  public static final class Params {
    private Integer inputSize;
    private Integer lowerBound;
    private Integer minSize;
    private Integer upperBound;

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

    /** The value of {@code lowerBound}, or null. */
    public Integer lowerBound() {
      return lowerBound;
    }

    /** Sets {@code lowerBound}. */
    public Params lowerBound(int lowerBound) {
      this.lowerBound = lowerBound;
      return this;
    }

    /** The value of {@code minSize}, or null. */
    public Integer minSize() {
      return minSize;
    }

    /** Sets {@code minSize}. */
    public Params minSize(int minSize) {
      this.minSize = minSize;
      return this;
    }

    /** The value of {@code upperBound}, or null. */
    public Integer upperBound() {
      return upperBound;
    }

    /** Sets {@code upperBound}. */
    public Params upperBound(int upperBound) {
      this.upperBound = upperBound;
      return this;
    }
  }

  /** The components of {@code anyline/image.lineart}; null takes the default. */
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

  /** The result of {@code anyline/image.lineart}. */
  public static final class Result {
    private final GGenImage image;
    private final AnylineImageLineart request;

    Result(GGenImage image, AnylineImageLineart request) {
      this.image = image;
      this.request = request;
    }

    /** The output {@code image}. */
    public GGenImage image() {
      return image;
    }

    /** The request as run, with defaults and the seed filled in. */
    public AnylineImageLineart request() {
      return request;
    }
  }
}
