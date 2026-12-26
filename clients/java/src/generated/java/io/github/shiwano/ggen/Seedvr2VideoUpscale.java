// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/** A request of {@code seedvr2/video.upscale}. */
public final class Seedvr2VideoUpscale extends GGenRequest<Seedvr2VideoUpscale.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenVideoFormats formats;
  private Components components;

  /** An empty request. */
  public Seedvr2VideoUpscale() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public Seedvr2VideoUpscale inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public Seedvr2VideoUpscale params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenVideoFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public Seedvr2VideoUpscale formats(GGenVideoFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public Seedvr2VideoUpscale components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("seedvr2/video.upscale", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "audio"),
        result.take(GGenImages.class, "frames"),
        result.take(GGenImage.class, "image"),
        result.take(GGenVideo.class, "video"),
        Json.convert(result.request(), Seedvr2VideoUpscale.class));
  }

  /** The inputs of {@code seedvr2/video.upscale}. */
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

  /** The params of {@code seedvr2/video.upscale}; null takes the default. */
  public static final class Params {
    private Integer resolution;
    private Long seed;
    private Integer temporalChunkSize;

    /** No values. */
    public Params() {}

    /** The value of {@code resolution}, or null. */
    public Integer resolution() {
      return resolution;
    }

    /** Sets {@code resolution}. */
    public Params resolution(int resolution) {
      this.resolution = resolution;
      return this;
    }

    /** The value of {@code seed}, or null. */
    public Long seed() {
      return seed;
    }

    /** Sets {@code seed}. */
    public Params seed(long seed) {
      this.seed = seed;
      return this;
    }

    /** The value of {@code temporalChunkSize}, or null. */
    public Integer temporalChunkSize() {
      return temporalChunkSize;
    }

    /** Sets {@code temporalChunkSize}. */
    public Params temporalChunkSize(int temporalChunkSize) {
      this.temporalChunkSize = temporalChunkSize;
      return this;
    }
  }

  /** The components of {@code seedvr2/video.upscale}; null takes the default. */
  public static final class Components {
    private GGenComponent diffusionModel;
    private GGenComponent vae;

    /** No components. */
    public Components() {}

    /** The value of {@code diffusionModel}, or null. */
    public GGenComponent diffusionModel() {
      return diffusionModel;
    }

    /** Sets {@code diffusionModel}. */
    public Components diffusionModel(GGenComponent diffusionModel) {
      this.diffusionModel = diffusionModel;
      return this;
    }

    /** The value of {@code vae}, or null. */
    public GGenComponent vae() {
      return vae;
    }

    /** Sets {@code vae}. */
    public Components vae(GGenComponent vae) {
      this.vae = vae;
      return this;
    }
  }

  /** The result of {@code seedvr2/video.upscale}. Only the outputs of its formats are set. */
  public static final class Result {
    private final GGenAudio audio;
    private final GGenImages frames;
    private final GGenImage image;
    private final GGenVideo video;
    private final Seedvr2VideoUpscale request;

    Result(
        GGenAudio audio,
        GGenImages frames,
        GGenImage image,
        GGenVideo video,
        Seedvr2VideoUpscale request) {
      this.audio = audio;
      this.frames = frames;
      this.image = image;
      this.video = video;
      this.request = request;
    }

    /** The output {@code audio}, set with {@link GGenVideoFormats#audio}. */
    public GGenAudio audio() {
      return audio;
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
    public Seedvr2VideoUpscale request() {
      return request;
    }
  }
}
