// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code minimax_h3:ref2va_base/video.generate}. */
public final class MinimaxH3Ref2vaBaseVideoGenerate
    extends GGenRequest<MinimaxH3Ref2vaBaseVideoGenerate.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenVideoFormats formats;
  private Components components;

  /** An empty request. */
  public MinimaxH3Ref2vaBaseVideoGenerate() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public MinimaxH3Ref2vaBaseVideoGenerate inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public MinimaxH3Ref2vaBaseVideoGenerate params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenVideoFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public MinimaxH3Ref2vaBaseVideoGenerate formats(GGenVideoFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public MinimaxH3Ref2vaBaseVideoGenerate components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("minimax_h3:ref2va_base/video.generate", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "audio"),
        result.take(GGenImages.class, "frames"),
        result.take(GGenImage.class, "image"),
        result.take(GGenVideo.class, "video"),
        Json.convert(result.request(), MinimaxH3Ref2vaBaseVideoGenerate.class));
  }

  /** The inputs of {@code minimax_h3:ref2va_base/video.generate}. */
  public static final class Inputs {
    private List<GGenMedia> audios;
    private List<GGenGuideMedia> guideAudios;
    private List<GGenGuideMedia> guideImages;
    private Integer height;
    private List<GGenMedia> images;
    private String prompt;
    private List<GGenVideoInput> videos;
    private Integer width;

    /** No values. */
    public Inputs() {}

    /** The value of {@code audios}, or null. */
    public List<GGenMedia> audios() {
      return audios;
    }

    /** Sets {@code audios}. */
    public Inputs audios(List<GGenMedia> audios) {
      this.audios = audios;
      return this;
    }

    /** Sets {@code audios}. */
    public Inputs audios(GGenMedia... audios) {
      this.audios = List.of(audios);
      return this;
    }

    /** Sets {@code audios} to the files at {@code paths}. */
    public Inputs audios(String... paths) {
      this.audios = Stream.of(paths).map(GGenInputs::media).toList();
      return this;
    }

    /** The value of {@code guideAudios}, or null. */
    public List<GGenGuideMedia> guideAudios() {
      return guideAudios;
    }

    /** Sets {@code guideAudios}. */
    public Inputs guideAudios(List<GGenGuideMedia> guideAudios) {
      this.guideAudios = guideAudios;
      return this;
    }

    /** Sets {@code guideAudios}. */
    public Inputs guideAudios(GGenGuideMedia... guideAudios) {
      this.guideAudios = List.of(guideAudios);
      return this;
    }

    /** The value of {@code guideImages}, or null. */
    public List<GGenGuideMedia> guideImages() {
      return guideImages;
    }

    /** Sets {@code guideImages}. */
    public Inputs guideImages(List<GGenGuideMedia> guideImages) {
      this.guideImages = guideImages;
      return this;
    }

    /** Sets {@code guideImages}. */
    public Inputs guideImages(GGenGuideMedia... guideImages) {
      this.guideImages = List.of(guideImages);
      return this;
    }

    /** The value of {@code height}, or null. */
    public Integer height() {
      return height;
    }

    /** Sets {@code height}. */
    public Inputs height(int height) {
      this.height = height;
      return this;
    }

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

    /** The value of {@code width}, or null. */
    public Integer width() {
      return width;
    }

    /** Sets {@code width}. */
    public Inputs width(int width) {
      this.width = width;
      return this;
    }
  }

  /** The params of {@code minimax_h3:ref2va_base/video.generate}; null takes the default. */
  public static final class Params {
    private Double cfgScale;
    private Double duration;
    private Double eta;
    private Integer fps;
    private Integer length;
    private String refImageSize;
    private String sampler;
    private String scheduler;
    private Long seed;
    private Double shift;
    private Integer steps;

    /** No values. */
    public Params() {}

    /** The value of {@code cfgScale}, or null. */
    public Double cfgScale() {
      return cfgScale;
    }

    /** Sets {@code cfgScale}. */
    public Params cfgScale(double cfgScale) {
      this.cfgScale = cfgScale;
      return this;
    }

    /** The value of {@code duration}, or null. */
    public Double duration() {
      return duration;
    }

    /** Sets {@code duration}. */
    public Params duration(double duration) {
      this.duration = duration;
      return this;
    }

    /** The value of {@code eta}, or null. */
    public Double eta() {
      return eta;
    }

    /** Sets {@code eta}. */
    public Params eta(double eta) {
      this.eta = eta;
      return this;
    }

    /** The value of {@code fps}, or null. */
    public Integer fps() {
      return fps;
    }

    /** Sets {@code fps}. */
    public Params fps(int fps) {
      this.fps = fps;
      return this;
    }

    /** The value of {@code length}, or null. */
    public Integer length() {
      return length;
    }

    /** Sets {@code length}. */
    public Params length(int length) {
      this.length = length;
      return this;
    }

    /** The value of {@code refImageSize}, or null. */
    public String refImageSize() {
      return refImageSize;
    }

    /** Sets {@code refImageSize}. */
    public Params refImageSize(String refImageSize) {
      this.refImageSize = refImageSize;
      return this;
    }

    /** The value of {@code sampler}, or null. */
    public String sampler() {
      return sampler;
    }

    /** Sets {@code sampler}. */
    public Params sampler(String sampler) {
      this.sampler = sampler;
      return this;
    }

    /** The value of {@code scheduler}, or null. */
    public String scheduler() {
      return scheduler;
    }

    /** Sets {@code scheduler}. */
    public Params scheduler(String scheduler) {
      this.scheduler = scheduler;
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

    /** The value of {@code shift}, or null. */
    public Double shift() {
      return shift;
    }

    /** Sets {@code shift}. */
    public Params shift(double shift) {
      this.shift = shift;
      return this;
    }

    /** The value of {@code steps}, or null. */
    public Integer steps() {
      return steps;
    }

    /** Sets {@code steps}. */
    public Params steps(int steps) {
      this.steps = steps;
      return this;
    }
  }

  /** The components of {@code minimax_h3:ref2va_base/video.generate}; null takes the default. */
  public static final class Components {
    private GGenComponent audioVae;
    private GGenComponentWithLoras diffusionModel;
    private GGenComponentWithLoras llm;
    private GGenComponent vae;

    /** No components. */
    public Components() {}

    /** The value of {@code audioVae}, or null. */
    public GGenComponent audioVae() {
      return audioVae;
    }

    /** Sets {@code audioVae}. */
    public Components audioVae(GGenComponent audioVae) {
      this.audioVae = audioVae;
      return this;
    }

    /** The value of {@code diffusionModel}, or null. */
    public GGenComponentWithLoras diffusionModel() {
      return diffusionModel;
    }

    /** Sets {@code diffusionModel}. */
    public Components diffusionModel(GGenComponentWithLoras diffusionModel) {
      this.diffusionModel = diffusionModel;
      return this;
    }

    /** The value of {@code llm}, or null. */
    public GGenComponentWithLoras llm() {
      return llm;
    }

    /** Sets {@code llm}. */
    public Components llm(GGenComponentWithLoras llm) {
      this.llm = llm;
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

  /**
   * The result of {@code minimax_h3:ref2va_base/video.generate}. Only the outputs of its formats
   * are set.
   */
  public static final class Result {
    private final GGenAudio audio;
    private final GGenImages frames;
    private final GGenImage image;
    private final GGenVideo video;
    private final MinimaxH3Ref2vaBaseVideoGenerate request;

    Result(
        GGenAudio audio,
        GGenImages frames,
        GGenImage image,
        GGenVideo video,
        MinimaxH3Ref2vaBaseVideoGenerate request) {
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
    public MinimaxH3Ref2vaBaseVideoGenerate request() {
      return request;
    }
  }
}
