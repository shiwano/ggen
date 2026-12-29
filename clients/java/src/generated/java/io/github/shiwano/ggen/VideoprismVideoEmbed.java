// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/** A request of {@code videoprism/video.embed}. */
public final class VideoprismVideoEmbed extends GGenRequest<VideoprismVideoEmbed.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private Components components;

  /** An empty request. */
  public VideoprismVideoEmbed() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public VideoprismVideoEmbed inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public VideoprismVideoEmbed params(Params params) {
    this.params = params;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public VideoprismVideoEmbed components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("videoprism/video.embed", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenEmbedding.class, "embedding"),
        Json.convert(result.request(), VideoprismVideoEmbed.class));
  }

  /** The inputs of {@code videoprism/video.embed}. */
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

  /** The params of {@code videoprism/video.embed}; null takes the default. */
  public static final class Params {

    /** No values. */
    public Params() {}
  }

  /** The components of {@code videoprism/video.embed}; null takes the default. */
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

  /** The result of {@code videoprism/video.embed}. */
  public static final class Result {
    private final GGenEmbedding embedding;
    private final VideoprismVideoEmbed request;

    Result(GGenEmbedding embedding, VideoprismVideoEmbed request) {
      this.embedding = embedding;
      this.request = request;
    }

    /** The output {@code embedding}. */
    public GGenEmbedding embedding() {
      return embedding;
    }

    /** The request as run, with defaults and the seed filled in. */
    public VideoprismVideoEmbed request() {
      return request;
    }
  }
}
