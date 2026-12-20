package io.github.shiwano.ggen;

import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.function.Consumer;

/** What {@link GGen#bundle} ships with an app: the binaries of a platform and weights. */
public final class GGenBundleOptions {
  final List<GGenModel> models = new ArrayList<>();
  String platform;
  List<GGenBackend> backends;
  Path binaryDir;
  List<Path> modelDirs;
  String hfToken;
  String civitaiToken;
  boolean verify;
  Consumer<GGenBundleProgress> onProgress;

  /** Nothing to bundle. */
  public GGenBundleOptions() {}

  /** Adds the kinds whose default weights go to the model dirs. */
  public GGenBundleOptions models(String... kinds) {
    for (String kind : kinds) {
      models.add(new GGenModel(kind));
    }
    return this;
  }

  /** Adds the kinds, each with the components that replace its defaults. */
  public GGenBundleOptions models(GGenModel... models) {
    this.models.addAll(List.of(models));
    return this;
  }

  /**
   * Sets the platform of the binaries: {@code linux-x86_64}, {@code linux-arm64}, {@code
   * windows-x86_64} or {@code darwin-arm64}. The default is this machine's.
   */
  public GGenBundleOptions platform(String platform) {
    this.platform = platform;
    return this;
  }

  /** Sets the backends whose binaries go to {@code <binaryDir>/<server version>}, given with it. */
  public GGenBundleOptions backends(GGenBackend... backends) {
    this.backends = List.of(backends);
    return this;
  }

  /** Sets where the binaries go, given with {@link #backends}. */
  public GGenBundleOptions binaryDir(Path binaryDir) {
    this.binaryDir = binaryDir;
    return this;
  }

  /** Adds each directory as a {@code --model-dir}. The default is the binary's. */
  public GGenBundleOptions modelDir(Path... dirs) {
    if (modelDirs == null) {
      modelDirs = new ArrayList<>();
    }
    modelDirs.addAll(List.of(dirs));
    return this;
  }

  /** Passes {@code hfToken} to the process as {@code HF_TOKEN}. */
  public GGenBundleOptions hfToken(String hfToken) {
    this.hfToken = hfToken;
    return this;
  }

  /** Passes {@code civitaiToken} to the process as {@code CIVITAI_TOKEN}. */
  public GGenBundleOptions civitaiToken(String civitaiToken) {
    this.civitaiToken = civitaiToken;
    return this;
  }

  /**
   * Computes the SHA-256 of each weight already in the model dirs instead of trusting its record.
   */
  public GGenBundleOptions verify(boolean verify) {
    this.verify = verify;
    return this;
  }

  /** Calls {@code onProgress} with the progress of fetching the weights of each kind. */
  public GGenBundleOptions onProgress(Consumer<GGenBundleProgress> onProgress) {
    this.onProgress = onProgress;
    return this;
  }
}
