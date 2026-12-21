// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/** A request of {@code siglip2/text.embed}. */
public final class Siglip2TextEmbed extends GGenRequest<Siglip2TextEmbed.Result> {
  private Inputs inputs = new Inputs();
  private Params params = new Params();
  private Components components;

  /** An empty request. */
  public Siglip2TextEmbed() {}

  /** The inputs. */
  public Inputs inputs() {
    return inputs;
  }

  /** Sets the inputs. */
  public Siglip2TextEmbed inputs(Inputs inputs) {
    this.inputs = inputs;
    return this;
  }

  /** The params. */
  public Params params() {
    return params;
  }

  /** Sets the params. */
  public Siglip2TextEmbed params(Params params) {
    this.params = params;
    return this;
  }

  /** The components that replace the defaults, or null. */
  public Components components() {
    return components;
  }

  /** Sets the components that replace the defaults. */
  public Siglip2TextEmbed components(Components components) {
    this.components = components;
    return this;
  }

  @Override
  com.fasterxml.jackson.databind.node.ObjectNode encode() {
    return withKind("siglip2/text.embed", Json.MAPPER.valueToTree(this));
  }

  @Override
  Result decode(GGenResult result) {
    return new Result(
        result.take(GGenEmbedding.class, "embedding"),
        Json.convert(result.request(), Siglip2TextEmbed.class));
  }

  /** The inputs of {@code siglip2/text.embed}. */
  public static final class Inputs {
    private String prompt;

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
  }

  /** The params of {@code siglip2/text.embed}; null takes the default. */
  public static final class Params {

    /** No values. */
    public Params() {}
  }

  /** The components of {@code siglip2/text.embed}; null takes the default. */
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

  /** The result of {@code siglip2/text.embed}. */
  public static final class Result {
    private final GGenEmbedding embedding;
    private final Siglip2TextEmbed request;

    Result(GGenEmbedding embedding, Siglip2TextEmbed request) {
      this.embedding = embedding;
      this.request = request;
    }

    /** The output {@code embedding}. */
    public GGenEmbedding embedding() {
      return embedding;
    }

    /** The request as run, with defaults and the seed filled in. */
    public Siglip2TextEmbed request() {
      return request;
    }
  }
}
