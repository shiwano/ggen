// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/** A request of {@code videomae/video.classify}. */
public final class VideomaeVideoClassify extends GGenRequest<VideomaeVideoClassify.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private Components components;

  /** An empty request. */
  public VideomaeVideoClassify() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public VideomaeVideoClassify inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public VideomaeVideoClassify params(Params params) {
    this.params = params;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public VideomaeVideoClassify components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("videomae/video.classify", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenClasses.class, "classes"),
        Json.convert(result.request(), VideomaeVideoClassify.class));
  }

  /** The inputs of {@code videomae/video.classify}. */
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

  /** The params of {@code videomae/video.classify}; null takes the default. */
  public static final class Params {

    /** No values. */
    public Params() {}
  }

  /** The components of {@code videomae/video.classify}; null takes the default. */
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

  /** The result of {@code videomae/video.classify}. */
  public static final class Result {
    private final GGenClasses classes;
    private final VideomaeVideoClassify request;

    Result(GGenClasses classes, VideomaeVideoClassify request) {
      this.classes = classes;
      this.request = request;
    }

    /** The output {@code classes}. */
    public GGenClasses classes() {
      return classes;
    }

    /** The request as run, with defaults and the seed filled in. */
    public VideomaeVideoClassify request() {
      return request;
    }
  }
}
