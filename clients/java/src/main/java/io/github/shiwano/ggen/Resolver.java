package io.github.shiwano.ggen;

import io.github.shiwano.ggen.Binaries.Entry;
import io.github.shiwano.ggen.Binaries.Manifest;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.function.Consumer;
import java.util.stream.Collectors;
import java.util.stream.Stream;

/** Chooses the backend and makes its binary ready, for one call. */
final class Resolver {
  record Resolved(Path path, GGenBackend backend) {}

  private record Detected(GGenBackend backend, boolean missing) {}

  private interface Lister {
    List<GGenDevice> list() throws IOException, InterruptedException;
  }

  private record Named(String name, Lister lister) {}

  private final BinaryOptions options;
  private final Path root;
  private final Path binaryDir;
  private final String version = GGenVersion.SERVER;
  private final String platform;
  private final String releases;
  private Manifest merged;

  private Resolver(BinaryOptions options) {
    this.options = options;
    this.platform = Binaries.platform();
    this.root =
        options.binaryDir() != null
            ? options.binaryDir()
            : Binaries.defaultBinaryDir(System::getenv);
    this.binaryDir = root.resolve(version);
    this.releases = options.releases() != null ? options.releases() : Binaries.RELEASES;
  }

  /**
   * The ggen executable of {@code backend}, auto for null, downloading it unless download is off.
   */
  static Resolved resolve(BinaryOptions options, GGenBackend backend) throws InterruptedException {
    return unwrapped(() -> resolveWrapped(options, backend));
  }

  private static Resolved resolveWrapped(BinaryOptions options, GGenBackend backend)
      throws InterruptedException {
    Resolver r = new Resolver(options);
    return r.settled(() -> r.choose(backend));
  }

  /**
   * Runs {@code ggen devices} with the first binary in binaryDir that runs, the fallback's first,
   * else with ggen-probe, else, when the manifest has none for the platform, with the downloaded
   * fallback: Metal on macOS arm64, CPU elsewhere.
   */
  static List<GGenDevice> listDevices(BinaryOptions options) throws InterruptedException {
    return unwrapped(() -> {
      Resolver r = new Resolver(options);
      return r.settled(r::findDevices);
    });
  }

  private interface Wrapped<T> {
    T call() throws InterruptedException;
  }

  private static <T> T unwrapped(Wrapped<T> call) throws InterruptedException {
    try {
      return call.call();
    } catch (HandlerFailure e) {
      throw e.thrown;
    }
  }

  /** What onDownload threw, carried past the catches that try the next backend. */
  private static final class HandlerFailure extends RuntimeException {
    private static final long serialVersionUID = 1L;

    final transient RuntimeException thrown;

    HandlerFailure(RuntimeException thrown) {
      super(null, null, false, false);
      this.thrown = thrown;
    }
  }

  private interface Call<T> {
    T call() throws IOException, InterruptedException;
  }

  /** The interruption in place of a failure while the thread was interrupted. */
  private <T> T settled(Call<T> call) throws InterruptedException {
    try {
      return call.call();
    } catch (IOException e) {
      if (Thread.interrupted()) {
        throw new InterruptedException();
      }
      throw GGenException.unavailable(binaryDir + ": " + Binaries.describe(e));
    } catch (GGenException e) {
      if (Thread.interrupted()) {
        throw new InterruptedException();
      }
      throw e;
    }
  }

  private Resolved choose(GGenBackend backend) throws IOException, InterruptedException {
    if (options.download()) {
      Binaries.removeAbandoned(binaryDir, platform);
    }
    if (backend == null) {
      Detected detected;
      try {
        detected = detect(false);
      } catch (GGenException | IOException e) {
        if (!options.download()) {
          throw e;
        }
        detected = detect(true);
      }
      if (detected.missing()) {
        mergedManifest();
        detected = detect(true);
      }
      backend = detected.backend();
    }
    return new Resolved(ensure(backend), backend);
  }

  private Manifest known() throws IOException {
    return Binaries.savedManifest(binaryDir, version);
  }

  private Manifest mergedManifest() throws IOException, InterruptedException {
    if (merged != null) {
      return merged;
    }
    Manifest release = Binaries.releaseManifest(binaryDir, version, releases);
    Manifest saved = known();
    Map<String, Entry> archives = new LinkedHashMap<>();
    Map<String, Entry> probes = new LinkedHashMap<>();
    for (Manifest source : new Manifest[] {release, saved}) {
      if (source != null) {
        archives.putAll(source.archives());
        probes.putAll(source.probes());
      }
    }
    merged = new Manifest(version, archives, probes);
    return merged;
  }

  private Path ensure(GGenBackend backend) throws IOException, InterruptedException {
    Path path = Binaries.executable(binaryDir, platform, backend);
    String key = platform + "-" + backend.value();
    if (Files.exists(path)) {
      Manifest known = known();
      Entry entry = known != null ? known.archives().get(key) : null;
      String recorded;
      try {
        recorded = Files.readString(binaryDir.resolve(key).resolve(Binaries.ARCHIVE_DIGEST));
      } catch (IOException e) {
        recorded = null;
      }
      if (entry == null || recorded == null) {
        Binaries.checkVersion(path, version);
      } else if (!recorded.trim().equalsIgnoreCase(entry.sha256())) {
        throw GGenException.unavailable(
            binaryDir.resolve(key)
                + " holds another archive than the manifest of "
                + version
                + "; remove it");
      }
      return path;
    }
    if (!options.download()) {
      throw GGenException.unavailable(path + " not found and download is false");
    }
    Manifest source = known();
    if (source == null || !source.archives().containsKey(key)) {
      source = mergedManifest();
    }
    Consumer<GGenDownloadProgress> onDownload = options.onDownload();
    Binaries.install(
        source,
        binaryDir,
        platform,
        backend,
        onDownload == null
            ? null
            : p -> {
              try {
                onDownload.accept(p);
              } catch (RuntimeException e) {
                throw new HandlerFailure(e);
              }
            });
    if (options.pruneBinaries()) {
      Binaries.pruneVersions(root, version);
    }
    return path;
  }

  private List<GGenBackend> installed() {
    try (Stream<Path> names = Files.list(binaryDir)) {
      return names
          .map(p -> p.getFileName().toString())
          .sorted()
          .filter(name -> name.startsWith(platform + "-"))
          .map(name -> GGenBackend.of(name.substring(platform.length() + 1)))
          .filter(b -> b != null && Files.exists(Binaries.executable(binaryDir, platform, b)))
          .toList();
    } catch (IOException e) {
      return List.of();
    }
  }

  /** The backend auto chooses, and whether a better one may be missing from the saved manifest. */
  private Detected detect(boolean remote) throws IOException, InterruptedException {
    if (platform.equals("darwin-arm64")) {
      return new Detected(GGenBackend.METAL, false);
    }
    List<GGenBackend> installed = installed();
    Manifest source = null;
    String unreachable = "";
    boolean consulted = false;
    if (options.download()) {
      Manifest local = known();
      if (!remote && local != null) {
        source = local;
      } else if (remote || Binaries.AUTO_ORDER.stream().noneMatch(installed::contains)) {
        consulted = true;
        try {
          source = mergedManifest();
        } catch (GGenException | IOException e) {
          unreachable = " (" + messageOf(e) + ")";
        }
      }
    }
    Map<String, Entry> archives = source != null ? source.archives() : Map.of();
    List<GGenBackend> candidates =
        Binaries.AUTO_ORDER.stream()
            .filter(b -> installed.contains(b) || archives.containsKey(platform + "-" + b.value()))
            .toList();
    if (candidates.isEmpty()) {
      String where =
          binaryDir + (options.download() ? " or the manifest of " + version : "") + unreachable;
      throw GGenException.unavailable("no ggen binary for " + platform + " in " + where);
    }
    if ((consulted || !options.download()) && candidates.equals(List.of(GGenBackend.CPU))) {
      return new Detected(GGenBackend.CPU, false);
    }

    List<GGenBackend> order = new ArrayList<>();
    if (candidates.contains(GGenBackend.CPU)) {
      order.add(GGenBackend.CPU);
    }
    candidates.stream()
        .filter(b -> b != GGenBackend.CPU && installed.contains(b))
        .forEach(order::add);
    candidates.stream()
        .filter(b -> b != GGenBackend.CPU && !installed.contains(b))
        .forEach(order::add);
    Entry probe = source == null ? null : source.probes().get(platform);
    List<Named> listers = new ArrayList<>();
    for (GGenBackend b : order) {
      if (probe == null || installed.contains(b)) {
        listers.add(new Named(b.value(), () -> Binaries.devices(ensure(b))));
      }
    }
    if (probe != null && !installed.containsAll(order)) {
      listers.add(
          new Named(
              "ggen-probe",
              () -> Binaries.probeDevices(Binaries.ensureProbe(binaryDir, platform, probe))));
    }
    List<String> failures = new ArrayList<>();
    for (Named l : listers) {
      List<GGenDevice> listed;
      try {
        listed = l.lister().list();
      } catch (GGenException | IOException e) {
        if (Thread.interrupted()) {
          throw new InterruptedException();
        }
        failures.add(l.name() + ": " + messageOf(e));
        continue;
      }
      List<GGenBackend> usable = candidates.stream().filter(b -> reports(listed, b)).toList();
      if (!usable.isEmpty()) {
        List<GGenBackend> better =
            Binaries.AUTO_ORDER.subList(0, Binaries.AUTO_ORDER.indexOf(usable.get(0)));
        boolean missing =
            options.download()
                && !consulted
                && better.stream()
                    .anyMatch(b ->
                        reports(listed, b)
                            && !installed.contains(b)
                            && !archives.containsKey(platform + "-" + b.value()));
        return new Detected(usable.get(0), missing);
      }
      failures.add(
          l.name()
              + ": none of "
              + candidates.stream().map(GGenBackend::value).collect(Collectors.joining(", "))
              + " has a device");
      break;
    }
    throw GGenException.unavailable(
        "no ggen backend for " + platform + " runs here (" + String.join("; ", failures) + ")");
  }

  private static boolean reports(List<GGenDevice> listed, GGenBackend backend) {
    return listed.stream().anyMatch(d -> d.backend() == backend);
  }

  private List<GGenDevice> findDevices() throws InterruptedException {
    GGenBackend fallback = Binaries.relayBackend(platform);
    List<GGenBackend> installed = new ArrayList<>();
    List<GGenBackend> order = new ArrayList<>();
    order.add(fallback);
    for (GGenBackend b : GGenBackend.values()) {
      if (b != fallback) {
        order.add(b);
      }
    }
    for (GGenBackend b : order) {
      if (Files.exists(Binaries.executable(binaryDir, platform, b))) {
        installed.add(b);
      }
    }
    List<Exception> errors = new ArrayList<>();
    List<String> tried = new ArrayList<>();
    for (GGenBackend b : installed) {
      tried.add(b.value());
      try {
        Resolved res = resolve(new BinaryOptions(root, false, false, null, releases), b);
        return Binaries.devices(res.path());
      } catch (GGenException e) {
        errors.add(e);
      }
    }
    Manifest source;
    try {
      source = known();
    } catch (GGenException | IOException e) {
      source = null;
    }
    if (source == null && options.download()) {
      try {
        source = Binaries.releaseManifest(binaryDir, version, releases);
      } catch (GGenException | IOException e) {
        source = null;
      }
    }
    Entry probe = source == null ? null : source.probes().get(platform);
    if (probe != null
        && (options.download() || Files.exists(Binaries.probePath(binaryDir, platform, probe)))) {
      tried.add("ggen-probe");
      try {
        return Binaries.probeDevices(Binaries.ensureProbe(binaryDir, platform, probe));
      } catch (GGenException | IOException e) {
        errors.add(e);
      }
    }
    if (probe == null && options.download() && !installed.contains(fallback)) {
      tried.add(fallback.value());
      try {
        return Binaries.devices(resolveWrapped(options, fallback).path());
      } catch (GGenException e) {
        errors.add(e);
      }
    }
    if (Thread.interrupted()) {
      throw new InterruptedException();
    }
    if (errors.isEmpty()) {
      throw GGenException.unavailable(
          "no ggen binary for " + platform + " in " + binaryDir + " and download is false");
    }
    if (errors.size() == 1) {
      if (errors.get(0) instanceof GGenException e) {
        throw e;
      }
      throw GGenException.unavailable(binaryDir + ": " + messageOf(errors.get(0)));
    }
    List<String> parts = new ArrayList<>();
    for (int i = 0; i < errors.size(); i++) {
      parts.add(tried.get(i) + ": " + messageOf(errors.get(i)));
    }
    GGenErrorCode code =
        errors.get(errors.size() - 1) instanceof GGenException e
            ? e.code()
            : GGenErrorCode.BINARY_UNAVAILABLE;
    throw new GGenException(code, String.join("; ", parts));
  }

  static String messageOf(Exception e) {
    return e instanceof GGenException ? e.getMessage() : Binaries.describe(e);
  }
}
