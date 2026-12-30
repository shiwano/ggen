package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.io.UncheckedIOException;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.ByteBuffer;
import java.nio.charset.CharacterCodingException;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.nio.file.FileSystem;
import java.nio.file.FileSystems;
import java.nio.file.Files;
import java.nio.file.LinkOption;
import java.nio.file.NoSuchFileException;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.nio.file.attribute.PosixFilePermission;
import java.nio.file.attribute.PosixFilePermissions;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.time.Duration;
import java.time.Instant;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;
import java.util.HexFormat;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.UUID;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutionException;
import java.util.function.Consumer;
import java.util.function.Function;
import java.util.function.LongConsumer;
import java.util.regex.Pattern;
import java.util.stream.Stream;
import java.util.zip.ZipEntry;
import java.util.zip.ZipFile;

/** The ggen binaries of a release: its manifest, their download and their checks. */
final class Binaries {
  static final String RELEASES = "https://github.com/shiwano/ggen/releases/download";
  static final String MANIFEST = "manifest.json";
  static final String ARCHIVE_DIGEST = ".archive-sha256";
  private static final long DOWNLOAD_INTERVAL_NANOS = Duration.ofMillis(250).toNanos();
  private static final Duration ABANDONED = Duration.ofHours(1);
  static final List<GGenBackend> AUTO_ORDER =
      List.of(GGenBackend.CUDA, GGenBackend.ROCM, GGenBackend.VULKAN, GGenBackend.CPU);

  private static final Pattern HEX_DIGEST = Pattern.compile("^[0-9a-fA-F]{64}$");
  private static final Pattern VERSION =
      Pattern.compile("^[0-9]+\\.[0-9]+\\.[0-9]+(?:[-+][0-9A-Za-z.+-]+)?$");
  private static final Set<PosixFilePermission> EXECUTABLE =
      PosixFilePermissions.fromString("rwxr-xr-x");
  private static final Set<PosixFilePermission> REGULAR =
      PosixFilePermissions.fromString("rw-r--r--");
  private static final HttpClient HTTP =
      HttpClient.newBuilder()
          .followRedirects(HttpClient.Redirect.NORMAL)
          .connectTimeout(Duration.ofSeconds(30))
          .build();

  record Entry(String url, String sha256, long size) {}

  record Manifest(String version, Map<String, Entry> archives, Map<String, Entry> probes) {}

  private Binaries() {}

  static String platform() {
    String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
    String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
    String system =
        os.startsWith("linux")
            ? "linux"
            : os.startsWith("mac") || os.startsWith("darwin")
                ? "darwin"
                : os.startsWith("windows") ? "windows" : null;
    String machine =
        switch (arch) {
          case "amd64", "x86_64" -> "x86_64";
          case "aarch64", "arm64" -> "arm64";
          default -> null;
        };
    if (system == null || machine == null) {
      throw GGenException.unavailable("unsupported platform " + os + "-" + arch);
    }
    return system + "-" + machine;
  }

  static boolean isWindows() {
    return System.getProperty("os.name", "").toLowerCase(Locale.ROOT).startsWith("windows");
  }

  /** The platform's lightest binary, for a process that runs no engine. */
  static GGenBackend relayBackend(String platform) {
    return platform.equals("darwin-arm64") ? GGenBackend.METAL : GGenBackend.CPU;
  }

  static Path defaultBinaryDir(Function<String, String> env) {
    String dir = nonEmpty(env.apply("GGEN_BINARY_DIR"));
    if (dir == null) {
      String base = nonEmpty(env.apply("XDG_CACHE_HOME"));
      if (base == null) {
        String home = nonEmpty(env.apply(isWindows() ? "USERPROFILE" : "HOME"));
        if (home == null) {
          home = nonEmpty(System.getProperty("user.home"));
        }
        if (home == null) {
          throw GGenException.unavailable("no home directory for the default binaryDir");
        }
        base = Path.of(home, ".cache").toString();
      }
      dir = Path.of(base, "ggen", "bin").toString();
    }
    return Path.of(dir);
  }

  private static String nonEmpty(String value) {
    return value == null || value.isEmpty() ? null : value;
  }

  static Path executable(Path binaryDir, String platform, GGenBackend backend) {
    return binaryDir
        .resolve(platform + "-" + backend.value())
        .resolve("bin")
        .resolve(isWindows() ? "ggen.exe" : "ggen");
  }

  static Manifest parseManifest(byte[] text, String origin) throws IOException {
    String decoded;
    try {
      decoded =
          StandardCharsets.UTF_8
              .newDecoder()
              .onMalformedInput(CodingErrorAction.REPORT)
              .onUnmappableCharacter(CodingErrorAction.REPORT)
              .decode(ByteBuffer.wrap(text))
              .toString();
    } catch (CharacterCodingException e) {
      throw new IOException(origin + ": not UTF-8");
    }
    JsonNode root;
    try {
      root = Json.MAPPER.readTree(decoded);
    } catch (IOException e) {
      throw new IOException(origin + ": " + e.getMessage());
    }
    if (root == null
        || !root.isObject()
        || !root.path("version").isTextual()
        || !root.path("archives").isObject()) {
      throw new IOException(origin + ": not a manifest");
    }
    return new Manifest(
        root.get("version").asText(),
        entries(root.get("archives"), origin),
        entries(root.get("probes"), origin));
  }

  private static Map<String, Entry> entries(JsonNode node, String origin) throws IOException {
    Map<String, Entry> entries = new LinkedHashMap<>();
    if (node == null || node.isNull()) {
      return entries;
    }
    if (!node.isObject()) {
      throw new IOException(origin + ": not a manifest");
    }
    for (Map.Entry<String, JsonNode> field : node.properties()) {
      JsonNode e = field.getValue();
      JsonNode url = e.get("url");
      JsonNode sha256 = e.get("sha256");
      JsonNode size = e.get("size");
      if (url == null
          || !url.isTextual()
          || sha256 == null
          || !sha256.isTextual()
          || size == null
          || !size.isNumber()
          || !HEX_DIGEST.matcher(sha256.asText()).matches()
          || size.asDouble() <= 0
          || !httpUrl(url.asText())) {
        throw new IOException(origin + ": invalid entry " + field.getKey());
      }
      entries.put(field.getKey(), new Entry(url.asText(), sha256.asText(), size.asLong()));
    }
    return entries;
  }

  private static boolean httpUrl(String url) {
    return url.startsWith("http://") || url.startsWith("https://");
  }

  private static boolean readable(byte[] text) {
    try {
      parseManifest(text, MANIFEST);
      return true;
    } catch (IOException e) {
      return false;
    }
  }

  /**
   * {@code <binaryDir>/manifest.json}, or null when it is absent or unreadable; one of another
   * version is refused.
   */
  static Manifest savedManifest(Path binaryDir, String version) throws IOException {
    Path path = binaryDir.resolve(MANIFEST);
    byte[] text;
    try {
      text = Files.readAllBytes(path);
    } catch (IOException e) {
      return null;
    }
    if (!readable(text)) {
      return null;
    }
    Manifest manifest = parseManifest(text, path.toString());
    if (!manifest.version().equals(version)) {
      throw GGenException.unavailable(
          binaryDir
              + " holds the binaries of ggen "
              + manifest.version()
              + ", not "
              + version
              + "; use another binaryDir");
    }
    return manifest;
  }

  /**
   * The manifest of the release of {@code version}, saved as {@code <binaryDir>/manifest.json} when
   * none is there.
   */
  static Manifest releaseManifest(Path binaryDir, String version, String releases)
      throws IOException, InterruptedException {
    String url = releases + "/v" + version + "/" + MANIFEST;
    byte[] text;
    Manifest manifest;
    try {
      ByteArrayOutputStream body = new ByteArrayOutputStream();
      httpGet(url, in -> in.transferTo(body));
      text = body.toByteArray();
      manifest = parseManifest(text, url);
      if (!manifest.version().equals(version)) {
        throw new IOException("version " + manifest.version() + ", expected " + version);
      }
    } catch (IOException e) {
      if (Thread.interrupted()) {
        throw new InterruptedException();
      }
      throw GGenException.unavailable(url + ": " + describe(e));
    }
    saveManifest(binaryDir, text);
    savedManifest(binaryDir, version);
    return manifest;
  }

  /** Writes {@code text} as {@code <binaryDir>/manifest.json} unless a readable one is there. */
  private static void saveManifest(Path binaryDir, byte[] text) throws IOException {
    Path path = binaryDir.resolve(MANIFEST);
    try {
      if (readable(Files.readAllBytes(path))) {
        return;
      }
    } catch (IOException e) {
      // absent or unreadable
    }
    Files.createDirectories(binaryDir);
    Path temp = binaryDir.resolve("." + MANIFEST + "." + UUID.randomUUID());
    try {
      Files.write(temp, text);
      Files.move(temp, path, StandardCopyOption.REPLACE_EXISTING);
    } finally {
      Files.deleteIfExists(temp);
    }
  }

  static void checkVersion(Path binary, String version) throws InterruptedException {
    String out = new String(run(binary, List.of("--version")), StandardCharsets.UTF_8).trim();
    String[] fields = out.split("\\s+");
    String actual = fields.length > 0 ? fields[fields.length - 1] : "";
    if (!actual.equals(version)) {
      throw GGenException.unavailable(
          binary + " is ggen " + actual + ", not " + version + "; use another binaryDir");
    }
  }

  /**
   * Runs {@code binary} with {@code args} and returns its stdout. A failure to start is {@code
   * PROCESS_EXITED}, as is an exit with a failure, marked as exited.
   */
  static byte[] run(Path binary, List<String> args) throws InterruptedException {
    return run(binary, args, null);
  }

  /**
   * Runs {@code binary} as {@link #run(Path, List)}, without the caller's {@code GGEN_API_KEY} and
   * with {@code env} added when it is not null; an {@code error} it prints to stdout on a failure
   * is thrown as that error.
   */
  static byte[] run(Path binary, List<String> args, Map<String, String> env)
      throws InterruptedException {
    List<String> command = new ArrayList<>();
    command.add(binary.toString());
    command.addAll(args);
    String line = String.join(" ", command);
    Process process;
    try {
      ProcessBuilder builder =
          new ProcessBuilder(command).redirectInput(ProcessBuilder.Redirect.PIPE);
      if (env != null) {
        builder.environment().remove("GGEN_API_KEY");
        builder.environment().putAll(env);
      }
      process = builder.start();
    } catch (IOException e) {
      throw new GGenException(GGenErrorCode.PROCESS_EXITED, line + ": " + describe(e));
    }
    try {
      process.getOutputStream().close();
      ByteArrayOutputStream stderr = new ByteArrayOutputStream();
      Thread drain =
          Thread.ofVirtual()
              .start(() -> {
                try (InputStream err = process.getErrorStream()) {
                  err.transferTo(stderr);
                } catch (IOException e) {
                  // the process ended
                }
              });
      CompletableFuture<byte[]> read = new CompletableFuture<>();
      Thread.ofVirtual()
          .start(() -> {
            try (InputStream out = process.getInputStream()) {
              read.complete(out.readAllBytes());
            } catch (IOException e) {
              read.completeExceptionally(e);
            }
          });
      int status = process.waitFor();
      byte[] stdout;
      try {
        stdout = read.get();
      } catch (ExecutionException e) {
        throw (IOException) e.getCause();
      }
      drain.join();
      if (status != 0) {
        byte[] tail = stderr.toByteArray();
        int from = Math.max(0, tail.length - 8192);
        String stderrTail = new String(tail, from, tail.length - from, StandardCharsets.UTF_8);
        if (env != null) {
          JsonNode printed;
          try {
            printed = Json.MAPPER.readTree(stdout);
          } catch (IOException ignored) {
            printed = null;
          }
          if (printed != null && printed.path("error").isObject()) {
            throw Session.errorOf(printed.get("error"), null, stderrTail);
          }
        }
        GGenException e =
            new GGenException(
                GGenErrorCode.PROCESS_EXITED,
                line + " exited with " + status,
                null,
                null,
                stderrTail);
        e.exited = true;
        throw e;
      }
      return stdout;
    } catch (IOException e) {
      throw new GGenException(GGenErrorCode.PROCESS_EXITED, line + ": " + describe(e));
    } finally {
      if (process.isAlive()) {
        process.destroyForcibly();
      }
    }
  }

  static List<GGenDevice> devices(Path binary) throws InterruptedException {
    return parseDevices(run(binary, List.of("devices")));
  }

  static List<GGenDevice> probeDevices(Path probe) throws InterruptedException {
    return parseDevices(run(probe, List.of()));
  }

  private static List<GGenDevice> parseDevices(byte[] text) {
    JsonNode devices;
    try {
      devices = Json.MAPPER.readTree(text).get("devices");
    } catch (IOException | RuntimeException e) {
      throw GGenException.unavailable("unreadable devices: " + e);
    }
    if (devices == null || !devices.isArray()) {
      throw GGenException.unavailable("no devices in the output");
    }
    List<GGenDevice> listed = new ArrayList<>();
    for (JsonNode device : devices) {
      listed.add(Json.convert(device, GGenDevice.class));
    }
    return Collections.unmodifiableList(listed);
  }

  static Path probePath(Path binaryDir, String platform, Entry entry) {
    String name = entry.sha256().toLowerCase(Locale.ROOT) + (isWindows() ? ".exe" : "");
    return binaryDir.resolve(platform + "-probe").resolve(name);
  }

  /** Downloads {@code ggen-probe} unless it is there. */
  static Path ensureProbe(Path binaryDir, String platform, Entry entry)
      throws IOException, InterruptedException {
    Path path = probePath(binaryDir, platform, entry);
    if (Files.exists(path)) {
      return path;
    }
    Path dir = path.getParent();
    Files.createDirectories(dir);
    Path temp = dir.resolve("." + UUID.randomUUID());
    try {
      unavailable(entry, () -> fetchArchive(entry, temp, null));
      if (!isWindows()) {
        Files.setPosixFilePermissions(temp, EXECUTABLE);
      }
      try {
        Files.move(temp, path, StandardCopyOption.ATOMIC_MOVE);
      } catch (IOException e) {
        if (!Files.exists(path)) {
          throw e;
        }
      }
    } finally {
      Files.deleteIfExists(temp);
    }
    return path;
  }

  static void install(
      Manifest source,
      Path binaryDir,
      String platform,
      GGenBackend backend,
      Consumer<GGenDownloadProgress> onDownload)
      throws IOException, InterruptedException {
    String key = platform + "-" + backend.value();
    Entry entry = source.archives().get(key);
    if (entry == null) {
      throw GGenException.unavailable(
          "no archive for " + key + " in the manifest of " + source.version());
    }
    Path dest = binaryDir.resolve(key);
    Files.createDirectories(binaryDir);
    Path temp = Files.createTempDirectory(binaryDir, "." + key + "-");
    try {
      Path archive = temp.resolve("archive.zip");
      unavailable(
          entry,
          () -> {
            fetchArchive(
                entry,
                archive,
                completed -> {
                  if (onDownload != null) {
                    onDownload.accept(new GGenDownloadProgress(backend, completed, entry.size()));
                  }
                });
            extract(archive, temp.resolve(key));
          });
      Path exe = executable(temp, platform, backend);
      if (!Files.exists(exe)) {
        throw GGenException.unavailable(entry.url() + ": no ggen executable in the archive");
      }
      if (!isWindows()) {
        Files.setPosixFilePermissions(exe, EXECUTABLE);
      }
      Files.writeString(temp.resolve(key).resolve(ARCHIVE_DIGEST), entry.sha256() + "\n");
      try {
        Files.move(temp.resolve(key), dest, StandardCopyOption.ATOMIC_MOVE);
      } catch (IOException e) {
        if (!Files.exists(executable(binaryDir, platform, backend))) {
          throw GGenException.unavailable(
              dest + " exists without the ggen executable; remove it (" + describe(e) + ")");
        }
        String recorded;
        try {
          recorded = Files.readString(dest.resolve(ARCHIVE_DIGEST)).trim();
        } catch (IOException missing) {
          recorded = "";
        }
        if (!recorded.equalsIgnoreCase(entry.sha256())) {
          throw GGenException.unavailable(
              dest + " holds another archive than " + entry.url() + "; remove it");
        }
      }
    } finally {
      deleteRecursively(temp);
    }
  }

  interface Step {
    void run() throws IOException, InterruptedException;
  }

  private static void unavailable(Entry entry, Step step) throws IOException, InterruptedException {
    try {
      step.run();
    } catch (IOException e) {
      if (Thread.interrupted()) {
        throw new InterruptedException();
      }
      throw GGenException.unavailable(entry.url() + ": " + describe(e));
    }
  }

  private static void fetchArchive(Entry entry, Path path, LongConsumer progress)
      throws IOException, InterruptedException {
    MessageDigest digest;
    try {
      digest = MessageDigest.getInstance("SHA-256");
    } catch (NoSuchAlgorithmException e) {
      throw new IllegalStateException(e);
    }
    try (OutputStream file = Files.newOutputStream(path)) {
      httpGet(
          entry.url(),
          body -> {
            byte[] buffer = new byte[64 << 10];
            long completed = 0;
            long reported = 0;
            long reportedBytes = 0;
            boolean first = true;
            int n;
            while ((n = body.read(buffer)) != -1) {
              digest.update(buffer, 0, n);
              file.write(buffer, 0, n);
              completed += n;
              long now = System.nanoTime();
              if (progress != null && (first || now - reported >= DOWNLOAD_INTERVAL_NANOS)) {
                first = false;
                reported = now;
                reportedBytes = completed;
                progress.accept(completed);
              }
            }
            if (progress != null && reportedBytes != completed) {
              progress.accept(completed);
            }
          });
    }
    String actual = HexFormat.of().formatHex(digest.digest());
    if (!actual.equals(entry.sha256().toLowerCase(Locale.ROOT))) {
      throw GGenException.unavailable(
          entry.url() + ": SHA-256 " + actual + " does not match " + entry.sha256());
    }
  }

  interface BodyReader {
    void read(InputStream body) throws IOException;
  }

  /** Passes the body of a successful GET to {@code read}, following redirects. */
  static void httpGet(String url, BodyReader read) throws IOException, InterruptedException {
    HttpResponse<InputStream> response;
    try {
      HttpRequest request =
          HttpRequest.newBuilder(URI.create(url)).timeout(Duration.ofSeconds(60)).GET().build();
      response = HTTP.send(request, HttpResponse.BodyHandlers.ofInputStream());
    } catch (IllegalArgumentException e) {
      throw new IOException(e.getMessage(), e);
    }
    try (InputStream body = new IdleBody(response.body())) {
      int status = response.statusCode();
      if (status < 200 || status > 299) {
        throw new IOException("HTTP " + status);
      }
      read.read(body);
    }
  }

  private static void checkNames(Path archive) throws IOException {
    try (ZipFile zip = new ZipFile(archive.toFile())) {
      for (ZipEntry entry : Collections.list(zip.entries())) {
        String name = entry.getName();
        if (name.contains("\\")
            || name.startsWith("/")
            || Stream.of(name.split("/", -1)).anyMatch(p -> p.equals("..") || p.contains(":"))) {
          throw new IOException(archive + ": unsafe entry " + name);
        }
      }
    }
  }

  static void extract(Path archive, Path dest) throws IOException {
    try {
      checkNames(archive);
    } catch (java.util.zip.ZipException e) {
      throw new IOException(archive + ": " + describe(e), e);
    }
    try (ZipFile zip = new ZipFile(archive.toFile());
        FileSystem modes =
            FileSystems.newFileSystem(
                archive,
                Map.of("enablePosixFileAttributes", "true", "defaultPermissions", REGULAR))) {
      for (ZipEntry entry : Collections.list(zip.entries())) {
        String name = entry.getName();
        Path target = dest;
        for (String part : name.split("/", -1)) {
          if (!part.isEmpty()) {
            target = target.resolve(part);
          }
        }
        if (entry.isDirectory()) {
          Files.createDirectories(target);
          continue;
        }
        Files.createDirectories(target.getParent());
        try (InputStream in = zip.getInputStream(entry)) {
          Files.copy(in, target, StandardCopyOption.REPLACE_EXISTING);
        } catch (IOException e) {
          throw new IOException(archive + ": " + name + ": " + describe(e), e);
        }
        if (!isWindows()) {
          Set<PosixFilePermission> mode;
          try {
            mode = Files.getPosixFilePermissions(modes.getPath(name));
          } catch (UnsupportedOperationException | IOException e) {
            mode = Set.of();
          }
          Files.setPosixFilePermissions(target, mode.isEmpty() ? REGULAR : mode);
        }
      }
    } catch (java.util.zip.ZipException e) {
      throw new IOException(archive + ": " + describe(e), e);
    }
  }

  /** Removes the directories of the other versions in {@code root}, ignoring a failure. */
  static void pruneVersions(Path root, String version) {
    List<Path> others;
    try (Stream<Path> names = Files.list(root)) {
      others =
          names
              .filter(p -> Files.isDirectory(p, LinkOption.NOFOLLOW_LINKS))
              .filter(p -> {
                String name = p.getFileName().toString();
                return !name.equals(version) && VERSION.matcher(name).matches();
              })
              .toList();
    } catch (IOException | UncheckedIOException e) {
      return;
    }
    for (Path other : others) {
      try {
        deleteRecursively(other);
      } catch (UncheckedIOException e) {
        // left behind
      }
    }
  }

  /**
   * Removes the temporary directories of downloads to {@code binaryDir} that wrote nothing for an
   * hour, ignoring a failure.
   */
  static void removeAbandoned(Path binaryDir, String platform) {
    List<Path> temps;
    try (Stream<Path> names = Files.list(binaryDir)) {
      temps =
          names
              .filter(p -> Files.isDirectory(p, LinkOption.NOFOLLOW_LINKS))
              .filter(p -> p.getFileName().toString().startsWith("." + platform + "-"))
              .toList();
    } catch (IOException | UncheckedIOException e) {
      return;
    }
    for (Path temp : temps) {
      try {
        Instant last = Files.getLastModifiedTime(temp).toInstant();
        Path archive = temp.resolve("archive.zip");
        if (Files.exists(archive)) {
          Instant written = Files.getLastModifiedTime(archive).toInstant();
          last = written.isAfter(last) ? written : last;
        }
        if (last.isBefore(Instant.now().minus(ABANDONED))) {
          deleteRecursively(temp);
        }
      } catch (IOException | UncheckedIOException e) {
        // left behind
      }
    }
  }

  static void deleteRecursively(Path path) {
    try (Stream<Path> walk = Files.walk(path)) {
      for (Path p : walk.sorted(Comparator.reverseOrder()).toList()) {
        Files.deleteIfExists(p);
      }
    } catch (NoSuchFileException e) {
      // already gone
    } catch (IOException e) {
      // left behind
    }
  }

  static String describe(Exception e) {
    String message = e.getMessage();
    if (e instanceof NoSuchFileException) {
      return message + ": no such file";
    }
    if (e instanceof java.nio.file.FileSystemException fs && fs.getReason() == null) {
      return message + ": " + e.getClass().getSimpleName();
    }
    if (message == null || message.isEmpty()) {
      return e.getClass().getSimpleName();
    }
    return message;
  }
}
