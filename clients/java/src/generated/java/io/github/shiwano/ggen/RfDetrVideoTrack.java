// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/** A request of {@code rf_detr/video.track}. */
public final class RfDetrVideoTrack extends GGenRequest<RfDetrVideoTrack.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private Components components;

  /** An empty request. */
  public RfDetrVideoTrack() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public RfDetrVideoTrack inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public RfDetrVideoTrack params(Params params) {
    this.params = params;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public RfDetrVideoTrack components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("rf_detr/video.track", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenTracks.class, "tracks"),
        Json.convert(result.request(), RfDetrVideoTrack.class));
  }

  /** The inputs of {@code rf_detr/video.track}. */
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

  /** The params of {@code rf_detr/video.track}; null takes the default. */
  public static final class Params {
    private List<Integer> cuts;
    private Integer maxLostFrames;
    private Double scoreThreshold;

    /** No values. */
    public Params() {}

    /** The value of {@code cuts}, or null. */
    public List<Integer> cuts() {
      return cuts;
    }

    /** Sets {@code cuts}. */
    public Params cuts(List<Integer> cuts) {
      this.cuts = cuts;
      return this;
    }

    /** Sets {@code cuts}. */
    public Params cuts(Integer... cuts) {
      this.cuts = List.of(cuts);
      return this;
    }

    /** The value of {@code maxLostFrames}, or null. */
    public Integer maxLostFrames() {
      return maxLostFrames;
    }

    /** Sets {@code maxLostFrames}. */
    public Params maxLostFrames(int maxLostFrames) {
      this.maxLostFrames = maxLostFrames;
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

  /** The components of {@code rf_detr/video.track}; null takes the default. */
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

  /** The result of {@code rf_detr/video.track}. */
  public static final class Result {
    private final GGenTracks tracks;
    private final RfDetrVideoTrack request;

    Result(GGenTracks tracks, RfDetrVideoTrack request) {
      this.tracks = tracks;
      this.request = request;
    }

    /** The output {@code tracks}. */
    public GGenTracks tracks() {
      return tracks;
    }

    /** The request as run, with defaults and the seed filled in. */
    public RfDetrVideoTrack request() {
      return request;
    }
  }
}
