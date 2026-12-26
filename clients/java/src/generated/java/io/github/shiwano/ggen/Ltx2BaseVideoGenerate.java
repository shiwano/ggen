// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;
import java.util.stream.Stream;

/** A request of {@code ltx2:base/video.generate}. */
public final class Ltx2BaseVideoGenerate extends GGenRequest<Ltx2BaseVideoGenerate.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private GGenVideoFormats formats;
  private Components components;

  /** An empty request. */
  public Ltx2BaseVideoGenerate() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public Ltx2BaseVideoGenerate inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public Ltx2BaseVideoGenerate params(Params params) {
    this.params = params;
    return this;
  }

  /** The output formats, or null for the default. */
  public GGenVideoFormats formats() {
    return formats;
  }

  /** Sets the output formats. */
  public Ltx2BaseVideoGenerate formats(GGenVideoFormats formats) {
    this.formats = formats;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public Ltx2BaseVideoGenerate components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("ltx2:base/video.generate", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenAudio.class, "audio"),
        result.take(GGenImages.class, "frames"),
        result.take(GGenImage.class, "image"),
        result.take(GGenVideo.class, "video"),
        Json.convert(result.request(), Ltx2BaseVideoGenerate.class));
  }

  /** The inputs of {@code ltx2:base/video.generate}. */
  public static final class Inputs {
    private Integer height;
    private List<GGenMedia> images;
    private String negativePrompt;
    private String prompt;
    private Integer width;

    /** No values. */
    public Inputs() {}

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

    /** The value of {@code negativePrompt}, or null. */
    public String negativePrompt() {
      return negativePrompt;
    }

    /** Sets {@code negativePrompt}. */
    public Inputs negativePrompt(String negativePrompt) {
      this.negativePrompt = negativePrompt;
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

  /** The params of {@code ltx2:base/video.generate}; null takes the default. */
  public static final class Params {
    private Double cfgScale;
    private Double duration;
    private Double eta;
    private Integer fps;
    private Double imageStrength;
    private Integer length;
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

    /** The value of {@code imageStrength}, or null. */
    public Double imageStrength() {
      return imageStrength;
    }

    /** Sets {@code imageStrength}. */
    public Params imageStrength(double imageStrength) {
      this.imageStrength = imageStrength;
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

  /** The components of {@code ltx2:base/video.generate}; null takes the default. */
  public static final class Components {
    private GGenComponent audioVae;
    private GGenComponentWithLoras diffusionModel;
    private GGenComponent embeddingsConnectors;
    private GGenComponent llm;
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

    /** The value of {@code embeddingsConnectors}, or null. */
    public GGenComponent embeddingsConnectors() {
      return embeddingsConnectors;
    }

    /** Sets {@code embeddingsConnectors}. */
    public Components embeddingsConnectors(GGenComponent embeddingsConnectors) {
      this.embeddingsConnectors = embeddingsConnectors;
      return this;
    }

    /** The value of {@code llm}, or null. */
    public GGenComponent llm() {
      return llm;
    }

    /** Sets {@code llm}. */
    public Components llm(GGenComponent llm) {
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

  /** The result of {@code ltx2:base/video.generate}. Only the outputs of its formats are set. */
  public static final class Result {
    private final GGenAudio audio;
    private final GGenImages frames;
    private final GGenImage image;
    private final GGenVideo video;
    private final Ltx2BaseVideoGenerate request;

    Result(
        GGenAudio audio,
        GGenImages frames,
        GGenImage image,
        GGenVideo video,
        Ltx2BaseVideoGenerate request) {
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
    public Ltx2BaseVideoGenerate request() {
      return request;
    }
  }
}
