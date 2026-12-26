// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/** A request of {@code sam2_1/video.segment}. */
public final class Sam21VideoSegment extends GGenRequest<Sam21VideoSegment.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenVideoFormats formats;
  private Components components;

  /** An empty request. */
  public Sam21VideoSegment() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public Sam21VideoSegment inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public Sam21VideoSegment params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenVideoFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public Sam21VideoSegment formats(GGenVideoFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public Sam21VideoSegment components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("sam2_1/video.segment", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenImages.class, "frames"),
        result.take(GGenImage.class, "image"),
        result.take(GGenVideo.class, "video"),
        Json.convert(result.request(), Sam21VideoSegment.class));
  }

  /** The inputs of {@code sam2_1/video.segment}. */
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

  /** The params of {@code sam2_1/video.segment}; null takes the default. */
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

  /** The components of {@code sam2_1/video.segment}; null takes the default. */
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

  /** The result of {@code sam2_1/video.segment}. Only the outputs of its formats are set. */
  public static final class Result {
    private final GGenImages frames;
    private final GGenImage image;
    private final GGenVideo video;
    private final Sam21VideoSegment request;

    Result(GGenImages frames, GGenImage image, GGenVideo video, Sam21VideoSegment request) {
      this.frames = frames;
      this.image = image;
      this.video = video;
      this.request = request;
    }

    /**
     * The output {@code frames}, set with {@link GGenVideoFormats#frames}, or {@link
     * GGenVideoFormats#images}.
     */
    public GGenImages frames() {
      return frames;
    }

    /** The output {@code image}, set with {@link GGenVideoFormats#image}. */
    public GGenImage image() {
      return image;
    }

    /**
     * The output {@code video}, set with {@link GGenVideoFormats#video}, the default, or {@link
     * GGenVideoFormats#frames}.
     */
    public GGenVideo video() {
      return video;
    }

    /** The request as run, with defaults and the seed filled in. */
    public Sam21VideoSegment request() {
      return request;
    }
  }
}
