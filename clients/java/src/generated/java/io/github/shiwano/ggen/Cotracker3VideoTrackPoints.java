// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/** A request of {@code cotracker3/video.track_points}. */
public final class Cotracker3VideoTrackPoints
    extends GGenRequest<Cotracker3VideoTrackPoints.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private Components components;

  /** An empty request. */
  public Cotracker3VideoTrackPoints() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public Cotracker3VideoTrackPoints inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public Cotracker3VideoTrackPoints params(Params params) {
    this.params = params;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public Cotracker3VideoTrackPoints components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("cotracker3/video.track_points", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenTrajectories.class, "trajectories"),
        Json.convert(result.request(), Cotracker3VideoTrackPoints.class));
  }

  /** The inputs of {@code cotracker3/video.track_points}. */
  public static final class Inputs {
    private List<GGenPoint> points;
    private List<GGenVideoInput> videos;

    /** No values. */
    public Inputs() {}

    /** The value of {@code points}, or null. */
    public List<GGenPoint> points() {
      return points;
    }

    /** Sets {@code points}. */
    public Inputs points(List<GGenPoint> points) {
      this.points = points;
      return this;
    }

    /** Sets {@code points}. */
    public Inputs points(GGenPoint... points) {
      this.points = List.of(points);
      return this;
    }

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

  /** The params of {@code cotracker3/video.track_points}; null takes the default. */
  public static final class Params {

    /** No values. */
    public Params() {}
  }

  /** The components of {@code cotracker3/video.track_points}; null takes the default. */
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

  /** The result of {@code cotracker3/video.track_points}. */
  public static final class Result {
    private final GGenTrajectories trajectories;
    private final Cotracker3VideoTrackPoints request;

    Result(GGenTrajectories trajectories, Cotracker3VideoTrackPoints request) {
      this.trajectories = trajectories;
      this.request = request;
    }

    /** The output {@code trajectories}. */
    public GGenTrajectories trajectories() {
      return trajectories;
    }

    /** The request as run, with defaults and the seed filled in. */
    public Cotracker3VideoTrackPoints request() {
      return request;
    }
  }
}
