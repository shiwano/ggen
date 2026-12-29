// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code dwpose/image.pose}. */
public final class DwposeImagePose extends GGenRequest<DwposeImagePose.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private Components components;

  /** An empty request. */
  public DwposeImagePose() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public DwposeImagePose inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public DwposeImagePose params(Params params) {
    this.params = params;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public DwposeImagePose components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("dwpose/image.pose", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenImage.class, "image"),
        result.take(GGenPoses.class, "poses"),
        Json.convert(result.request(), DwposeImagePose.class));
  }

  /** The inputs of {@code dwpose/image.pose}. */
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

  /** The params of {@code dwpose/image.pose}; null takes the default. */
  public static final class Params {
    private List<GGenBox> boxes;
    private Boolean drawBody;
    private Boolean drawFace;
    private Boolean drawHands;
    private Double scoreThreshold;

    /** No values. */
    public Params() {}

    /** The value of {@code boxes}, or null. */
    public List<GGenBox> boxes() {
      return boxes;
    }

    /** Sets {@code boxes}. */
    public Params boxes(List<GGenBox> boxes) {
      this.boxes = boxes;
      return this;
    }

    /** Sets {@code boxes}. */
    public Params boxes(GGenBox... boxes) {
      this.boxes = List.of(boxes);
      return this;
    }

    /** The value of {@code drawBody}, or null. */
    public Boolean drawBody() {
      return drawBody;
    }

    /** Sets {@code drawBody}. */
    public Params drawBody(boolean drawBody) {
      this.drawBody = drawBody;
      return this;
    }

    /** The value of {@code drawFace}, or null. */
    public Boolean drawFace() {
      return drawFace;
    }

    /** Sets {@code drawFace}. */
    public Params drawFace(boolean drawFace) {
      this.drawFace = drawFace;
      return this;
    }

    /** The value of {@code drawHands}, or null. */
    public Boolean drawHands() {
      return drawHands;
    }

    /** Sets {@code drawHands}. */
    public Params drawHands(boolean drawHands) {
      this.drawHands = drawHands;
      return this;
    }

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

  /** The components of {@code dwpose/image.pose}; null takes the default. */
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

  /** The result of {@code dwpose/image.pose}. */
  public static final class Result {
    private final GGenImage image;
    private final GGenPoses poses;
    private final DwposeImagePose request;

    Result(GGenImage image, GGenPoses poses, DwposeImagePose request) {
      this.image = image;
      this.poses = poses;
      this.request = request;
    }

    /** The output {@code image}. */
    public GGenImage image() {
      return image;
    }

    /** The output {@code poses}. */
    public GGenPoses poses() {
      return poses;
    }

    /** The request as run, with defaults and the seed filled in. */
    public DwposeImagePose request() {
      return request;
    }
  }
}
