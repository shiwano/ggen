package io.github.shiwano.ggen;

import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.function.Consumer;

/**
 * The options of a local ggen process.
 *
 * @param <T> the options class
 */
abstract class LocalOptions<T extends LocalOptions<T>> {
  List<Path> modelDirs;
  Path binaryDir;
  boolean pruneBinaries = true;
  GGenBackend backend;
  Integer device;
  boolean download = true;
  String engine;
  String hfToken;
  String civitaiToken;
  String apiKey;
  Consumer<GGenDownloadProgress> onDownload;
  String releases;
  final Map<String, String> env = new HashMap<>();

  LocalOptions() {}

  abstract T self();

  /** Adds each directory as a {@code --model-dir}. The default is the binary's. */
  public final T modelDir(Path... dirs) {
    if (modelDirs == null) {
      modelDirs = new ArrayList<>();
    }
    modelDirs.addAll(List.of(dirs));
    return self();
  }

  /**
   * Sets where the binaries are, in {@code <binaryDir>/<server version>}; by default {@code
   * ~/.cache/ggen/bin}.
   */
  public final T binaryDir(Path binaryDir) {
    this.binaryDir = binaryDir;
    return self();
  }

  /** With false, keeps the other versions' directories in binaryDir after downloading a binary. */
  public final T pruneBinaries(boolean pruneBinaries) {
    this.pruneBinaries = pruneBinaries;
    return self();
  }

  /**
   * Sets the backend. Null, the default, runs the first of CUDA, ROCm, Vulkan and CPU that {@link
   * GGen#devices} lists, and Metal on macOS arm64.
   */
  public final T backend(GGenBackend backend) {
    this.backend = backend;
    return self();
  }

  /** Sets the index of a device of the backend. The default is 0. */
  public final T device(int device) {
    this.device = device;
    return self();
  }

  /** With false, downloads neither the binary nor weights. */
  public final T download(boolean download) {
    this.download = download;
    return self();
  }

  /** Sets the engine; {@code fake} runs jobs without an engine or weights. */
  public final T engine(String engine) {
    this.engine = engine;
    return self();
  }

  /** Passes {@code hfToken} to the process as {@code HF_TOKEN}. */
  public final T hfToken(String hfToken) {
    this.hfToken = hfToken;
    return self();
  }

  /** Passes {@code civitaiToken} to the process as {@code CIVITAI_TOKEN}. */
  public final T civitaiToken(String civitaiToken) {
    this.civitaiToken = civitaiToken;
    return self();
  }

  /** Calls {@code onDownload} while the binary downloads. */
  public final T onDownload(Consumer<GGenDownloadProgress> onDownload) {
    this.onDownload = onDownload;
    return self();
  }

  final T releases(String releases) {
    this.releases = releases;
    return self();
  }

  /** Adds {@code name} to the environment of the process. */
  final T env(String name, String value) {
    env.put(name, value);
    return self();
  }

  final BinaryOptions binary() {
    return new BinaryOptions(binaryDir, pruneBinaries, download, onDownload, releases);
  }

  /** The arguments and environment of a local session or server on {@code backend}. */
  final void localArgs(GGenBackend backend, List<String> args, Map<String, String> env) {
    if (modelDirs != null) {
      for (Path dir : modelDirs) {
        args.add("--model-dir");
        args.add(dir.toString());
      }
    }
    args.add("--backend");
    args.add(backend.value());
    if (device != null) {
      args.add("--device");
      args.add(device.toString());
    }
    if (engine != null) {
      args.add("--engine");
      args.add(engine);
    }
    if (!download) {
      args.add("--offline");
    }
    if (hfToken != null) {
      env.put("HF_TOKEN", hfToken);
    }
    if (civitaiToken != null) {
      env.put("CIVITAI_TOKEN", civitaiToken);
    }
  }
}
