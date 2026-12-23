// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/** A request of {@code transnet2/video.shots}. */
public final class Transnet2VideoShots extends GGenRequest<Transnet2VideoShots.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private Components components;

  /** An empty request. */
  public Transnet2VideoShots() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public Transnet2VideoShots inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public Transnet2VideoShots params(Params params) {
    this.params = params;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public Transnet2VideoShots components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("transnet2/video.shots", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenShots.class, "shots"),
        Json.convert(result.request(), Transnet2VideoShots.class));
  }

  /** The inputs of {@code transnet2/video.shots}. */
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

  /** The params of {@code transnet2/video.shots}; null takes the default. */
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

  /** The components of {@code transnet2/video.shots}; null takes the default. */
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

  /** The result of {@code transnet2/video.shots}. */
  public static final class Result {
    private final GGenShots shots;
    private final Transnet2VideoShots request;

    Result(GGenShots shots, Transnet2VideoShots request) {
      this.shots = shots;
      this.request = request;
    }

    /** The output {@code shots}. */
    public GGenShots shots() {
      return shots;
    }

    /** The request as run, with defaults and the seed filled in. */
    public Transnet2VideoShots request() {
      return request;
    }
  }
}
