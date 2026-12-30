package io.github.shiwano.ggen;

import io.github.shiwano.ggen.Binaries.Entry;
import io.github.shiwano.ggen.Binaries.Manifest;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.function.Consumer;
import java.util.stream.Collectors;

/** Chooses the backend and makes its binary ready, for one call. */
final class Resolver {
  record Resolved(Path path, GGenBackend backend) {}

  private record Detected(GGenBackend backend, boolean missing) {}

  private interface Lister {
    List<GGenDevice> list() throws IOException, InterruptedException;
  }

  private record Named(String name, Lister lister) {}

  private record Failure(String name, Exception error) {
    @Override
    public String toString() {
      return name + ": " + messageOf(error);
    }
  }

  /** The devices that the lister {@code name} listed. */
  private record Found(String name, List<GGenDevice> devices) {
    boolean reports(GGenBackend backend) {
      return devices.stream().anyMatch(d -> d.backend() == backend);
    }
  }

  /**
   * The manifest auto chooses with, whether the release was asked for it, and why it is missing
   * then.
   */
  private record Source(Manifest manifest, boolean consulted, String unreachable) {}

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

  /** Those of {@code backends} whose executable is in binaryDir. */
  private List<GGenBackend> installed(List<GGenBackend> backends) {
    return backends.stream()
        .filter(b -> Files.exists(Binaries.executable(binaryDir, platform, b)))
        .toList();
  }

  /**
   * The first backend of AUTO_ORDER with a binary whose devices are here, and whether the devices
   * report a better one that only the release's manifest may have; {@code remote} asks the release
   * first.
   */
  private Detected detect(boolean remote) throws IOException, InterruptedException {
    if (platform.equals("darwin-arm64")) {
      return new Detected(GGenBackend.METAL, false);
    }
    List<GGenBackend> installed = installed(Binaries.AUTO_ORDER);
    Source source = source(remote, installed);
    List<GGenBackend> candidates = candidates(source, installed);
    boolean settled = source.consulted() || !options.download();
    if (settled && candidates.equals(List.of(GGenBackend.CPU))) {
      return new Detected(GGenBackend.CPU, false);
    }
    List<Failure> failures = new ArrayList<>();
    Found found = firstDevices(listers(candidates, installed, source.manifest()), failures);
    if (found != null) {
      for (GGenBackend b : candidates) {
        if (found.reports(b)) {
          List<GGenBackend> better = Binaries.AUTO_ORDER.subList(0, Binaries.AUTO_ORDER.indexOf(b));
          return new Detected(b, !settled && better.stream().anyMatch(found::reports));
        }
      }
      String names = candidates.stream().map(GGenBackend::value).collect(Collectors.joining(", "));
      failures.add(
          new Failure(
              found.name(), GGenException.unavailable("none of " + names + " has a device")));
    }
    throw GGenException.unavailable(
        "no ggen backend for " + platform + " runs here (" + describe(failures) + ")");
  }

  private Source source(boolean remote, List<GGenBackend> installed)
      throws IOException, InterruptedException {
    if (!options.download()) {
      return new Source(null, false, "");
    }
    Manifest saved = known();
    if (!remote && (saved != null || !installed.isEmpty())) {
      return new Source(saved, false, "");
    }
    try {
      return new Source(mergedManifest(), true, "");
    } catch (GGenException | IOException e) {
      return new Source(null, true, " (" + messageOf(e) + ")");
    }
  }

  /** The backends that are installed or have an archive, in the order of AUTO_ORDER. */
  private List<GGenBackend> candidates(Source source, List<GGenBackend> installed) {
    Map<String, Entry> archives =
        source.manifest() != null ? source.manifest().archives() : Map.of();
    List<GGenBackend> candidates =
        Binaries.AUTO_ORDER.stream()
            .filter(b -> installed.contains(b) || archives.containsKey(platform + "-" + b.value()))
            .toList();
    if (candidates.isEmpty()) {
      String where = binaryDir + (options.download() ? " or the manifest of " + version : "");
      throw GGenException.unavailable(
          "no ggen binary for " + platform + " in " + where + source.unreachable());
    }
    return candidates;
  }

  /**
   * The candidates' binaries, cpu's first, then the installed ones; ggen-probe stands in for those
   * not installed.
   */
  private List<Named> listers(
      List<GGenBackend> candidates, List<GGenBackend> installed, Manifest manifest) {
    Entry probe = manifest == null ? null : manifest.probes().get(platform);
    List<Named> listers = new ArrayList<>();
    candidates.stream()
        .sorted(
            Comparator.comparingInt(b -> b == GGenBackend.CPU ? 0 : installed.contains(b) ? 1 : 2))
        .filter(b -> probe == null || installed.contains(b))
        .forEach(b -> listers.add(new Named(b.value(), () -> Binaries.devices(ensure(b)))));
    if (listers.size() < candidates.size()) {
      listers.add(probeLister(probe));
    }
    return listers;
  }

  private List<GGenDevice> findDevices() throws IOException, InterruptedException {
    GGenBackend fallback = Binaries.relayBackend(platform);
    List<GGenBackend> order = new ArrayList<>(List.of(GGenBackend.values()));
    order.remove(fallback);
    order.add(0, fallback);
    List<GGenBackend> installed = installed(order);
    List<Failure> failures = new ArrayList<>();
    BinaryOptions local = new BinaryOptions(root, false, false, null, releases);
    Found found =
        firstDevices(installed.stream().map(b -> resolvedLister(b, local)).toList(), failures);
    if (found == null) {
      found = firstDevices(downloadedListers(fallback, installed), failures);
    }
    if (found != null) {
      return found.devices();
    }
    if (failures.isEmpty()) {
      throw GGenException.unavailable(
          "no ggen binary for " + platform + " in " + binaryDir + " and download is false");
    }
    Exception last = failures.get(failures.size() - 1).error();
    GGenErrorCode code =
        last instanceof GGenException e ? e.code() : GGenErrorCode.BINARY_UNAVAILABLE;
    if (failures.size() > 1) {
      throw new GGenException(code, describe(failures));
    }
    if (last instanceof GGenException e) {
      throw e;
    }
    throw GGenException.unavailable(binaryDir + ": " + messageOf(last));
  }

  /** What lists the devices when no installed binary does. */
  private List<Named> downloadedListers(GGenBackend fallback, List<GGenBackend> installed)
      throws InterruptedException {
    Manifest manifest = listingManifest();
    Entry probe = manifest == null ? null : manifest.probes().get(platform);
    if (probe != null) {
      boolean usable =
          options.download() || Files.exists(Binaries.probePath(binaryDir, platform, probe));
      return usable ? List.of(probeLister(probe)) : List.of();
    }
    return options.download() && !installed.contains(fallback)
        ? List.of(resolvedLister(fallback, options))
        : List.of();
  }

  private Manifest listingManifest() throws InterruptedException {
    Manifest saved;
    try {
      saved = known();
    } catch (GGenException | IOException e) {
      saved = null;
    }
    if (saved != null || !options.download()) {
      return saved;
    }
    try {
      return Binaries.releaseManifest(binaryDir, version, releases);
    } catch (GGenException | IOException e) {
      return null;
    }
  }

  private static Named resolvedLister(GGenBackend backend, BinaryOptions options) {
    return new Named(
        backend.value(), () -> Binaries.devices(resolveWrapped(options, backend).path()));
  }

  private Named probeLister(Entry probe) {
    return new Named(
        "ggen-probe",
        () -> Binaries.probeDevices(Binaries.ensureProbe(binaryDir, platform, probe)));
  }

  /**
   * What the first of {@code listers} that runs lists, or null; {@code failures} gets those before
   * it.
   */
  private static Found firstDevices(List<Named> listers, List<Failure> failures)
      throws InterruptedException {
    for (Named l : listers) {
      try {
        return new Found(l.name(), l.lister().list());
      } catch (GGenException | IOException e) {
        if (Thread.interrupted()) {
          throw new InterruptedException();
        }
        failures.add(new Failure(l.name(), e));
      }
    }
    return null;
  }

  private static String describe(List<Failure> failures) {
    return failures.stream().map(Failure::toString).collect(Collectors.joining("; "));
  }

  static String messageOf(Exception e) {
    return e instanceof GGenException ? e.getMessage() : Binaries.describe(e);
  }
}
