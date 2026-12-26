// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/** A request of {@code sam3_1/video.segment}. */
public final class Sam31VideoSegment extends GGenRequest<Sam31VideoSegment.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenVideoFormats formats;
  private Components components;

  /** An empty request. */
  public Sam31VideoSegment() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public Sam31VideoSegment inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public Sam31VideoSegment params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenVideoFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public Sam31VideoSegment formats(GGenVideoFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public Sam31VideoSegment components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("sam3_1/video.segment", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenImages.class, "frames"),
        result.take(GGenImage.class, "image"),
        result.take(GGenTracks.class, "tracks"),
        result.take(GGenVideo.class, "video"),
        Json.convert(result.request(), Sam31VideoSegment.class));
  }

  /** The inputs of {@code sam3_1/video.segment}. */
  public static final class Inputs {
    private String prompt;
    private List<GGenVideoInput> videos;

    /** No values. */
    public Inputs() {}

    /** The value of {@code prompt}, or null. */
    public String prompt() {
      return prompt;
    }

    /** Sets {@code prompt}. */
    public Inputs prompt(String prompt) {
      this.prompt = prompt;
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

  /** The params of {@code sam3_1/video.segment}; null takes the default. */
  public static final class Params {
    private Integer memoryHistory;
    private Integer pointerHistory;
    private Double scoreThreshold;

    /** No values. */
    public Params() {}

    /** The value of {@code memoryHistory}, or null. */
    public Integer memoryHistory() {
      return memoryHistory;
    }

    /** Sets {@code memoryHistory}. */
    public Params memoryHistory(int memoryHistory) {
      this.memoryHistory = memoryHistory;
      return this;
    }

    /** The value of {@code pointerHistory}, or null. */
    public Integer pointerHistory() {
      return pointerHistory;
    }

    /** Sets {@code pointerHistory}. */
    public Params pointerHistory(int pointerHistory) {
      this.pointerHistory = pointerHistory;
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

  /** The components of {@code sam3_1/video.segment}; null takes the default. */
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

  /** The result of {@code sam3_1/video.segment}. Only the outputs of its formats are set. */
  public static final class Result {
    private final GGenImages frames;
    private final GGenImage image;
    private final GGenTracks tracks;
    private final GGenVideo video;
    private final Sam31VideoSegment request;

    Result(
        GGenImages frames,
        GGenImage image,
        GGenTracks tracks,
        GGenVideo video,
        Sam31VideoSegment request) {
      this.frames = frames;
      this.image = image;
      this.tracks = tracks;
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

    /** The output {@code tracks}. */
    public GGenTracks tracks() {
      return tracks;
    }

    /**
     * The output {@code video}, set with {@link GGenVideoFormats#video}, the default, or {@link
     * GGenVideoFormats#frames}.
     */
    public GGenVideo video() {
      return video;
    }

    /** The request as run, with defaults and the seed filled in. */
    public Sam31VideoSegment request() {
      return request;
    }
  }
}
