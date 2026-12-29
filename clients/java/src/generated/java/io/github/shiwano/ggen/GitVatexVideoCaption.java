// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/** A request of {@code git:vatex/video.caption}. */
public final class GitVatexVideoCaption extends GGenRequest<GitVatexVideoCaption.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private Components components;

  /** An empty request. */
  public GitVatexVideoCaption() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public GitVatexVideoCaption inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public GitVatexVideoCaption params(Params params) {
    this.params = params;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public GitVatexVideoCaption components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("git:vatex/video.caption", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenCaption.class, "caption"),
        Json.convert(result.request(), GitVatexVideoCaption.class));
  }

  /** The inputs of {@code git:vatex/video.caption}. */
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

  /** The params of {@code git:vatex/video.caption}; null takes the default. */
  public static final class Params {

    /** No values. */
    public Params() {}
  }

  /** The components of {@code git:vatex/video.caption}; null takes the default. */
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

  /** The result of {@code git:vatex/video.caption}. */
  public static final class Result {
    private final GGenCaption caption;
    private final GitVatexVideoCaption request;

    Result(GGenCaption caption, GitVatexVideoCaption request) {
      this.caption = caption;
      this.request = request;
    }

    /** The output {@code caption}. */
    public GGenCaption caption() {
      return caption;
    }

    /** The request as run, with defaults and the seed filled in. */
    public GitVatexVideoCaption request() {
      return request;
    }
  }
}
