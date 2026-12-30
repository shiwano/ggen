package io.github.shiwano.ggen;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.fasterxml.jackson.core.type.TypeReference;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.ArrayNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import com.sun.net.httpserver.HttpServer;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.OutputStream;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.FileTime;
import java.nio.file.attribute.PosixFilePermissions;
import java.security.MessageDigest;
import java.time.Duration;
import java.time.Instant;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.HexFormat;
import java.util.List;
import java.util.Map;
import java.util.TreeSet;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.ThreadLocalRandom;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicReference;
import java.util.function.Consumer;
import java.util.function.Function;
import java.util.regex.Pattern;
import java.util.stream.Stream;
import java.util.zip.ZipEntry;
import java.util.zip.ZipOutputStream;
import org.junit.jupiter.api.Assumptions;
import org.junit.jupiter.api.DynamicTest;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.TestFactory;
import org.junit.jupiter.api.io.TempDir;

class BinariesTest {
  @TempDir Path temp;

  /** The release server of the cases. */
  static final class Release implements AutoCloseable {
    final HttpServer server;
    final Map<String, byte[]> files;
    final List<String> requests = new ArrayList<>();
    int status;
    byte[] body;
    boolean served;
    private final CountDownLatch closed = new CountDownLatch(1);
    private final ExecutorService handlers = Executors.newCachedThreadPool();

    Release(Map<String, byte[]> files) throws IOException {
      this.files = files;
      server = HttpServer.create(new InetSocketAddress(InetAddress.getLoopbackAddress(), 0), 0);
      server.createContext(
          "/",
          exchange -> {
            String path = exchange.getRequestURI().getPath();
            int code = 404;
            byte[] content = new byte[0];
            boolean stalled = path.startsWith("/stalled/");
            synchronized (this) {
              requests.add(path);
              if (path.equals("/v" + GGenVersion.SERVER + "/manifest.json")) {
                if (served) {
                  code = status;
                  content = body;
                }
              } else if (path.startsWith("/status/")) {
                code = Integer.parseInt(path.substring("/status/".length()));
              } else if (stalled) {
                code = 200;
                content = files.get(path.replace("/stalled/", "/archives/"));
              } else if (files.containsKey(path)) {
                code = 200;
                content = files.get(path);
              }
            }
            exchange.sendResponseHeaders(code, content.length == 0 ? -1 : content.length);
            if (stalled) {
              exchange.getResponseBody().write(content, 0, content.length / 2);
              exchange.getResponseBody().flush();
              try {
                closed.await();
              } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
              }
              exchange.close();
              return;
            }
            try (OutputStream out = exchange.getResponseBody()) {
              out.write(content);
            }
          });
      server.setExecutor(handlers);
      server.start();
    }

    String url() {
      return "http://127.0.0.1:" + server.getAddress().getPort();
    }

    ObjectNode entry(JsonNode spec, Function<String, String> path) {
      String name;
      String digest = null;
      if (spec.isTextual()) {
        name = spec.asText();
      } else {
        if (spec.has("status")) {
          return Json.MAPPER
              .createObjectNode()
              .put("url", url() + "/status/" + spec.get("status").asInt())
              .put("sha256", "0".repeat(64))
              .put("size", 1);
        }
        if (spec.has("stalled")) {
          name = spec.get("stalled").asText();
          return entry(spec.get("stalled"), path).put("url", url() + "/stalled/" + name + ".zip");
        }
        name = spec.get("archive").asText();
        digest = spec.path("sha256").asText(null);
      }
      byte[] content = files.get(path.apply(name));
      return Json.MAPPER
          .createObjectNode()
          .put("url", url() + path.apply(name))
          .put("sha256", digest != null ? digest : sha256(content))
          .put("size", content.length);
    }

    ObjectNode manifestOf(JsonNode spec, String platform) {
      ObjectNode archives = Json.MAPPER.createObjectNode();
      spec.path("archives")
          .properties()
          .forEach(e ->
              archives.set(
                  platform + "-" + e.getKey(),
                  entry(e.getValue(), name -> "/archives/" + name + ".zip")));
      ObjectNode manifest =
          Json.MAPPER
              .createObjectNode()
              .put("version", spec.path("version").asText(GGenVersion.SERVER));
      manifest.set("archives", archives);
      if (spec.has("probe")) {
        ObjectNode probes = Json.MAPPER.createObjectNode();
        probes.set(platform, entry(spec.get("probe"), name -> "/binaries/" + name));
        manifest.set("probes", probes);
      }
      return manifest;
    }

    @Override
    public void close() {
      closed.countDown();
      server.stop(0);
      handlers.shutdownNow();
    }
  }

  static String sha256(byte[] content) {
    try {
      return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(content));
    } catch (Exception e) {
      throw new IllegalStateException(e);
    }
  }

  static String shellQuote(String text) {
    return "'" + text.replace("'", "'\\''") + "'";
  }

  static byte[] script(JsonNode binary) {
    List<String> lines = new ArrayList<>(List.of("#!/bin/sh"));
    if (binary.path("probe").asBoolean()) {
      lines.add("[ $# -eq 0 ] || exit 2");
    }
    if (binary.has("exit")) {
      lines.add("exit " + binary.get("exit").asInt());
    }
    ArrayNode devices = Json.MAPPER.createArrayNode();
    for (JsonNode b : binary.path("devices")) {
      devices
          .addObject()
          .put("backend", b.asText())
          .put("index", 0)
          .put("name", b.asText())
          .put("memoryTotal", 1);
    }
    ObjectNode listed = Json.MAPPER.createObjectNode();
    listed.set("devices", devices);
    lines.add(
        "[ \"$1\" = --version ] && { echo \"ggen "
            + binary.path("version").asText(GGenVersion.SERVER)
            + "\"; exit; }");
    JsonNode session = binary.get("session");
    if (binary.has("print")) {
      lines.add("echo " + shellQuote(binary.get("print").asText()));
    } else if (session != null) {
      lines.add("[ \"$1\" = session ] || exit 2");
      for (JsonNode line : session.path("start")) {
        lines.add("printf '%s\\n' " + shellQuote(line.toString()));
      }
      for (JsonNode answer : session.path("reply")) {
        lines.add("read -r line");
        for (JsonNode line : answer) {
          lines.add("printf '%s\\n' " + shellQuote(line.toString()));
        }
      }
    } else {
      lines.add("echo '" + listed + "'");
    }
    return (String.join("\n", lines) + "\n").getBytes(StandardCharsets.UTF_8);
  }

  private static Map<String, byte[]> files(JsonNode fixtures) throws IOException {
    Map<String, byte[]> files = new HashMap<>();
    JsonNode binaries = fixtures.get("binaries");
    binaries.properties().forEach(e -> files.put("/binaries/" + e.getKey(), script(e.getValue())));
    for (var archive : fixtures.get("archives").properties()) {
      files.put("/archives/" + archive.getKey() + ".zip", zip(archive.getValue(), binaries));
    }
    return files;
  }

  /** A zip with the names of {@code archive} as they are and the mode of each entry. */
  private static byte[] zip(JsonNode archive, JsonNode binaries) throws IOException {
    ByteArrayOutputStream bytes = new ByteArrayOutputStream();
    try (ZipOutputStream out = new ZipOutputStream(bytes)) {
      for (var entry : archive.properties()) {
        JsonNode spec = entry.getValue();
        out.putNextEntry(new ZipEntry(entry.getKey()));
        if (spec.isTextual()) {
          out.write(script(binaries.get(spec.asText())));
        } else if (spec.has("random")) {
          int n = spec.get("random").asInt();
          byte[] random = new byte[(n + 1) / 2];
          ThreadLocalRandom.current().nextBytes(random);
          out.write(HexFormat.of().formatHex(random).getBytes(StandardCharsets.UTF_8), 0, n);
        } else {
          out.write(spec.get("text").asText().getBytes(StandardCharsets.UTF_8));
        }
        out.closeEntry();
      }
    }
    // ZipOutputStream writes no modes: set each in the central directory.
    ByteBuffer zip = ByteBuffer.wrap(bytes.toByteArray()).order(ByteOrder.LITTLE_ENDIAN);
    int at = zip.getInt(zip.limit() - 22 + 16);
    for (JsonNode spec : archive) {
      zip.put(at + 5, (byte) 3);
      zip.putInt(at + 38, (spec.isTextual() ? 0100755 : 0100644) << 16);
      at += 46 + zip.getShort(at + 28) + zip.getShort(at + 30) + zip.getShort(at + 32);
    }
    return zip.array();
  }

  @TestFactory
  Stream<DynamicTest> binaries() throws IOException {
    JsonNode fixtures =
        Json.MAPPER.readTree(Support.ROOT.resolve("tests/conformance/binaries.json").toFile());
    String platform = Binaries.platform();
    Map<String, byte[]> files = files(fixtures);
    Path runner = Support.testBinaryDir(temp.resolve("runner"));
    List<DynamicTest> tests = new ArrayList<>();
    int index = 0;
    for (JsonNode c : fixtures.get("cases")) {
      Path dir = temp.resolve("case" + index++);
      tests.add(
          DynamicTest.dynamicTest(
              c.get("name").asText(),
              () -> {
                for (JsonNode prefix : c.path("skip")) {
                  Assumptions.assumeFalse(
                      platform.startsWith(prefix.asText()), "not on " + platform);
                }
                List<GGen> sessions = new ArrayList<>();
                try (Release release = new Release(files)) {
                  for (JsonNode raw : c.get("steps")) {
                    String text =
                        raw.toString()
                            .replace("{platform}", platform)
                            .replace("{version}", GGenVersion.SERVER)
                            .replace("{binaryDir}", dir.toString().replace('\\', '/'));
                    step(release, Json.MAPPER.readTree(text), dir, platform, runner, sessions);
                  }
                } finally {
                  for (GGen session : sessions.reversed()) {
                    session.close();
                  }
                }
              }));
    }
    return tests.stream();
  }

  private void step(
      Release release, JsonNode s, Path dir, String platform, Path runner, List<GGen> sessions)
      throws Exception {
    if (s.has("release")) {
      JsonNode spec = s.get("release");
      synchronized (release) {
        release.served = true;
        if (spec.has("status")) {
          release.status = spec.get("status").asInt();
          release.body = new byte[0];
        } else {
          release.status = 200;
          release.body = Json.MAPPER.writeValueAsBytes(release.manifestOf(spec, platform));
        }
      }
    }
    Path versionDir = dir.resolve(GGenVersion.SERVER);
    if (s.has("save")) {
      Files.createDirectories(versionDir);
      Files.write(
          versionDir.resolve("manifest.json"),
          Json.MAPPER.writeValueAsBytes(release.manifestOf(s.get("save"), platform)));
    }
    for (var write : s.path("write").properties()) {
      Path target = dir.resolve(write.getKey());
      Files.createDirectories(target.getParent());
      Files.writeString(target, write.getValue().asText());
    }
    if (s.has("remove")) {
      Binaries.deleteRecursively(dir.resolve(s.get("remove").asText()));
    }
    for (var age : s.path("age").properties()) {
      Files.setLastModifiedTime(
          dir.resolve(age.getKey()),
          FileTime.from(Instant.now().minusSeconds(age.getValue().asLong())));
    }
    synchronized (release) {
      release.requests.clear();
    }

    List<GGenDownloadProgress> reports = Collections.synchronizedList(new ArrayList<>());
    List<Long> reportedAt = Collections.synchronizedList(new ArrayList<>());
    RuntimeException thrown = new GGenException(GGenErrorCode.INTERNAL, "thrown by onDownload");
    boolean throwing =
        s.path("resolve").path("throw").asBoolean()
            || s.path("listDevices").path("throw").asBoolean();
    Consumer<GGenDownloadProgress> onDownload =
        p -> {
          if (throwing) {
            throw thrown;
          }
          reportedAt.add(System.nanoTime());
          reports.add(p);
        };
    Resolver.Resolved resolved = null;
    List<GGenDevice> listed = null;
    Path path = null;
    GGenException error = null;
    Exception failure = null;
    try {
      if (s.has("resolve")) {
        JsonNode r = s.get("resolve");
        String backend = r.path("backend").asText("auto");
        Duration idleTimeout = IdleBody.timeout;
        if (r.has("idleTimeout")) {
          IdleBody.timeout = Duration.ofMillis(r.get("idleTimeout").asLong());
        }
        try {
          resolved =
              Resolver.resolve(
                  new BinaryOptions(
                      dir,
                      r.path("pruneBinaries").asBoolean(true),
                      r.path("download").asBoolean(true),
                      onDownload,
                      release.url()),
                  backend.equals("auto") ? null : GGenBackend.of(backend));
        } finally {
          IdleBody.timeout = idleTimeout;
        }
        path = resolved.path();
      } else if (s.has("listDevices")) {
        listed =
            Resolver.listDevices(
                new BinaryOptions(
                    dir,
                    true,
                    s.get("listDevices").path("download").asBoolean(true),
                    onDownload,
                    release.url()));
      } else if (s.has("open")) {
        sessions.add(
            GGen.open(
                new GGenOptions()
                    .binaryDir(dir)
                    .backend(GGenBackend.of(s.get("open").get("backend").asText()))
                    .releases(release.url())));
      } else if (s.has("instances")) {
        GGen.instances(new GGenOptions().binaryDir(dir));
      } else if (s.has("run")) {
        JsonNode g = s.get("run");
        sessions
            .getLast()
            .run(
                new GGenRawRequest(g.get("kind").asText())
                    .inputs(
                        Json.MAPPER.convertValue(
                            g.get("inputs"), new TypeReference<Map<String, Object>>() {})),
                new GGenJobOptions().id(g.get("id").asText()));
      } else if (s.has("bundle")) {
        JsonNode b = s.get("bundle");
        GGenBundleOptions options =
            new GGenBundleOptions().modelDir(Files.createTempDirectory(temp, "models"));
        for (JsonNode model : b.path("models")) {
          if (model.isTextual()) {
            options.models(model.asText());
          } else {
            options.models(Json.convert(model, BundleModel.class).model());
          }
        }
        options.verify(b.path("verify").asBoolean());
        if (b.has("platform")) {
          options.platform(b.get("platform").asText());
        }
        if (b.has("backends")) {
          List<GGenBackend> backends = new ArrayList<>();
          b.get("backends").forEach(name -> backends.add(GGenBackend.of(name.asText())));
          options.backends(backends.toArray(GGenBackend[]::new)).binaryDir(dir);
        }
        GGen.bundle(options, runner, GGenBackend.CPU, release.url(), "fake");
      } else if (s.has("defaultBinaryDir")) {
        JsonNode d = s.get("defaultBinaryDir");
        JsonNode env = d.path("env");
        path =
            Binaries.defaultBinaryDir(name ->
                env.has(name)
                    ? (env.get(name).isNull() ? null : env.get(name).asText())
                    : System.getenv(name));
      }
    } catch (Exception x) {
      failure = x;
      if (x instanceof GGenException g) {
        error = g;
      }
    }

    JsonNode e = s.path("expect");
    if (e.path("thrown").asBoolean()) {
      assertSame(thrown, failure);
    } else if (e.has("error")) {
      JsonNode want = e.get("error");
      assertInstanceOf(GGenException.class, error, "want " + want);
      assertEquals(
          GGenErrorCode.valueOf(want.get("code").asText()), error.code(), error.getMessage());
      if (want.has("message")) {
        assertTrue(
            Pattern.compile(want.get("message").asText()).matcher(error.getMessage()).find(),
            error.getMessage() + " does not match " + want.get("message"));
      }
    } else if (failure != null) {
      throw failure;
    }
    if (e.has("backend")) {
      assertEquals(e.get("backend").asText(), resolved.backend().value());
    }
    if (e.has("path")) {
      assertEquals(Path.of(e.get("path").asText()).normalize(), path.normalize());
      if (s.has("resolve") && !Binaries.isWindows()) {
        assertTrue(Files.isExecutable(path), path + " is not executable");
      }
    }
    if (e.has("devices")) {
      List<GGenDevice> want = new ArrayList<>();
      e.get("devices")
          .forEach(b -> want.add(new GGenDevice(GGenBackend.of(b.asText()), 0, b.asText(), 1)));
      assertEquals(want, listed);
    }
    for (var file : e.path("files").properties()) {
      assertEquals(
          file.getValue().asText(), Files.readString(dir.resolve(file.getKey())), file.getKey());
    }
    if (e.has("downloaded")) {
      long size = release.files.get("/archives/" + e.get("downloaded").asText() + ".zip").length;
      GGenDownloadProgress last = reports.isEmpty() ? null : reports.getLast();
      assertTrue(
          last != null && last.completed() == size && last.total() == size, "downloaded: " + last);
    }
    if (e.path("throttled").asBoolean()) {
      assertTrue(
          !reports.isEmpty() && reports.getFirst().completed() < reports.getFirst().total(),
          "the first report precedes the end");
      for (int i = 1; i < reports.size() - 1; i++) {
        long gap = (reportedAt.get(i) - reportedAt.get(i - 1)) / 1_000_000;
        assertTrue(gap >= 250, "report " + i + " came " + gap + " ms after the one before");
      }
    }
    if (e.has("requests")) {
      List<String> want = new ArrayList<>();
      e.get("requests").forEach(r -> want.add(r.asText()));
      synchronized (release) {
        assertEquals(want, release.requests);
      }
    }
    for (var entries : e.path("entries").properties()) {
      TreeSet<String> want = new TreeSet<>();
      entries.getValue().forEach(n -> want.add(n.asText()));
      TreeSet<String> got = new TreeSet<>();
      Path entryDir = dir.resolve(entries.getKey());
      if (Files.isDirectory(entryDir)) {
        try (Stream<Path> names = Files.list(entryDir)) {
          names.forEach(p -> got.add(p.getFileName().toString()));
        }
      }
      assertEquals(want, got, entries.getKey());
    }
    if (e.has("saved")) {
      assertEquals(
          release.manifestOf(e.get("saved"), platform),
          Json.MAPPER.readTree(versionDir.resolve("manifest.json").toFile()));
    }
  }

  /** A model of a bundle step: a kind with components. */
  record BundleModel(String kind, Map<String, GGenComponentWithLoras> components) {
    GGenModel model() {
      return new GGenModel(kind).components(components);
    }
  }

  @Test
  void aProbeWithASpaceInItsPathRunsWithoutArguments() throws Exception {
    Assumptions.assumeFalse(Binaries.isWindows(), "a shell script binary");
    Path dir = Files.createDirectories(temp.resolve("with space"));
    Path probe = dir.resolve("a probe");
    Files.writeString(
        probe,
        "#!/bin/sh\n[ $# -eq 0 ] || exit 2\n"
            + "echo '{\"devices\":[{\"backend\":\"cpu\",\"index\":0,\"name\":\"cpu\",\"memoryTotal\":1}]}'\n");
    Files.setPosixFilePermissions(probe, PosixFilePermissions.fromString("rwxr-xr-x"));
    assertEquals(
        List.of(new GGenDevice(GGenBackend.CPU, 0, "cpu", 1)), Binaries.probeDevices(probe));
  }

  @Test
  void anEntryWithoutAModeIsExtractedAsARegularFile() throws Exception {
    Assumptions.assumeFalse(Binaries.isWindows(), "POSIX permissions");
    Path zip = temp.resolve("archive.zip");
    try (var out = new ZipOutputStream(Files.newOutputStream(zip))) {
      out.putNextEntry(new ZipEntry("bin/ggen"));
      out.write(1);
      out.closeEntry();
    }
    Binaries.extract(zip, temp.resolve("out"));
    assertEquals(
        "rw-r--r--",
        PosixFilePermissions.toString(Files.getPosixFilePermissions(temp.resolve("out/bin/ggen"))));
  }

  @Test
  void aSavedManifestWithInvalidUtf8IsUnreadable() throws Exception {
    byte[] text =
        ("{\"version\":\""
                + GGenVersion.SERVER
                + "\",\"archives\":{\"x\":{\"url\":\"http://a/\u0000\",\"sha256\":\""
                + "0".repeat(64)
                + "\",\"size\":1}}}")
            .getBytes(StandardCharsets.UTF_8);
    int at = new String(text, StandardCharsets.UTF_8).indexOf('\u0000');
    text[at] = (byte) 0xff;
    Files.write(temp.resolve("manifest.json"), text);
    assertNull(Binaries.savedManifest(temp, GGenVersion.SERVER));
  }

  @Test
  void anArchiveUrlThatCannotBeRequestedIsBinaryUnavailable() throws Exception {
    String platform = Binaries.platform();
    for (String url : List.of("https://", "https:///x", "http://a b/")) {
      Files.writeString(
          temp.resolve("manifest.json"),
          "{\"version\":\""
              + GGenVersion.SERVER
              + "\",\"archives\":{\""
              + platform
              + "-cpu\":{\"url\":\""
              + url
              + "\",\"sha256\":\""
              + "0".repeat(64)
              + "\",\"size\":1}}}");
      Binaries.Manifest manifest = Binaries.savedManifest(temp, GGenVersion.SERVER);
      GGenException e =
          assertThrows(
              GGenException.class,
              () -> Binaries.install(manifest, temp, platform, GGenBackend.CPU, null));
      assertEquals(GGenErrorCode.BINARY_UNAVAILABLE, e.code(), url);
    }
  }

  @Test
  void thePackageRunsTheServerOfThisTreeAndSharesItsMajorAndMinor() throws Exception {
    String cargo = Files.readString(Support.ROOT.resolve("Cargo.toml"));
    var match =
        Pattern.compile("(?ms)^\\[package\\][^\\[]*?^version = \"([^\"]+)\"").matcher(cargo);
    assertTrue(match.find());
    assertEquals(match.group(1), GGenVersion.SERVER);
    String[] client = GGenVersion.VERSION.split("\\.");
    String[] server = GGenVersion.SERVER.split("\\.");
    assertTrue(
        client[0].equals(server[0])
            && client[1].equals(server[1])
            && Integer.parseInt(client[2]) >= Integer.parseInt(server[2]),
        "VERSION "
            + GGenVersion.VERSION
            + " must keep the major and minor of SERVER and a patch not below it");
  }

  @Test
  void aBodyFailsOnlyWhenItSendsNothingForTheIdleTimeout() throws Exception {
    Duration previous = IdleBody.timeout;
    IdleBody.timeout = Duration.ofSeconds(1);
    CountDownLatch release = new CountDownLatch(1);
    HttpServer server =
        HttpServer.create(new InetSocketAddress(InetAddress.getLoopbackAddress(), 0), 0);
    ExecutorService handlers = Executors.newCachedThreadPool();
    server.setExecutor(handlers);
    server.createContext(
        "/",
        exchange -> {
          exchange.sendResponseHeaders(200, 0);
          OutputStream out = exchange.getResponseBody();
          try {
            for (int i = 0; i < 6; ++i) {
              out.write('x');
              out.flush();
              Thread.sleep(400);
            }
            if (exchange.getRequestURI().getPath().equals("/stall")) {
              release.await(10, TimeUnit.SECONDS);
            }
          } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
          } catch (IOException e) {
            // The client went away.
          }
          exchange.close();
        });
    server.start();
    String url = "http://127.0.0.1:" + server.getAddress().getPort();
    try {
      ByteArrayOutputStream body = new ByteArrayOutputStream();
      Binaries.httpGet(url + "/trickle", in -> in.transferTo(body));
      assertEquals("xxxxxx", body.toString(StandardCharsets.UTF_8));
      ByteArrayOutputStream slow = new ByteArrayOutputStream();
      Binaries.httpGet(
          url + "/trickle",
          in -> {
            byte[] buffer = new byte[64];
            for (int n = 0; n >= 0; n = in.read(buffer)) {
              slow.write(buffer, 0, n);
              try {
                Thread.sleep(1500);
              } catch (InterruptedException e) {
                throw new AssertionError(e);
              }
            }
          });
      assertEquals("xxxxxx", slow.toString(StandardCharsets.UTF_8));
      IOException stalled =
          assertThrows(
              IOException.class,
              () ->
                  Binaries.httpGet(
                      url + "/stall", in -> in.transferTo(OutputStream.nullOutputStream())));
      assertEquals("no data for 1 s", stalled.getMessage());
    } finally {
      IdleBody.timeout = previous;
      release.countDown();
      server.stop(0);
      handlers.shutdownNow();
    }
  }

  @Test
  void anInterruptDuringTheArchiveBodyIsInterruptedExceptionAndClearsTheFlag() throws Exception {
    CountDownLatch release = new CountDownLatch(1);
    HttpServer stalled =
        HttpServer.create(new InetSocketAddress(InetAddress.getLoopbackAddress(), 0), 0);
    String url = "http://127.0.0.1:" + stalled.getAddress().getPort();
    ObjectNode manifest = Json.MAPPER.createObjectNode().put("version", GGenVersion.SERVER);
    manifest
        .putObject("archives")
        .putObject(Binaries.platform() + "-cpu")
        .put("url", url + "/archive.zip")
        .put("sha256", "0".repeat(64))
        .put("size", 100);
    byte[] manifestBytes = Json.MAPPER.writeValueAsBytes(manifest);
    stalled.createContext(
        "/",
        exchange -> {
          if (exchange.getRequestURI().getPath().endsWith("/manifest.json")) {
            exchange.sendResponseHeaders(200, manifestBytes.length);
            try (OutputStream out = exchange.getResponseBody()) {
              out.write(manifestBytes);
            }
            return;
          }
          exchange.sendResponseHeaders(200, 100);
          exchange.getResponseBody().write('x');
          exchange.getResponseBody().flush();
          try {
            release.await();
          } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
          }
          exchange.close();
        });
    stalled.start();
    try {
      AtomicReference<Throwable> outcome = new AtomicReference<>();
      AtomicReference<Boolean> stillInterrupted = new AtomicReference<>();
      Thread thread =
          Thread.ofPlatform()
              .start(() -> {
                try {
                  Resolver.resolve(
                      new BinaryOptions(
                          temp, true, true, p -> Thread.currentThread().interrupt(), url),
                      GGenBackend.CPU);
                  outcome.set(new AssertionError("resolved"));
                } catch (Throwable t) {
                  outcome.set(t);
                  stillInterrupted.set(Thread.currentThread().isInterrupted());
                }
              });
      thread.join(Duration.ofSeconds(30));
      assertFalse(thread.isAlive(), "the resolve ended");
      assertInstanceOf(InterruptedException.class, outcome.get(), String.valueOf(outcome.get()));
      assertFalse(stillInterrupted.get(), "the interrupt flag is cleared");
    } finally {
      release.countDown();
      stalled.stop(0);
    }
  }

  @Test
  void anInterruptStopsTheDownload() throws Exception {
    CountDownLatch requested = new CountDownLatch(1);
    CountDownLatch release = new CountDownLatch(1);
    HttpServer stalled =
        HttpServer.create(new InetSocketAddress(InetAddress.getLoopbackAddress(), 0), 0);
    stalled.createContext(
        "/",
        exchange -> {
          requested.countDown();
          try {
            release.await();
          } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
          }
          exchange.close();
        });
    stalled.start();
    try {
      AtomicReference<Throwable> outcome = new AtomicReference<>();
      Thread thread =
          Thread.ofPlatform()
              .start(() -> {
                try {
                  Resolver.resolve(
                      new BinaryOptions(
                          temp,
                          true,
                          true,
                          null,
                          "http://127.0.0.1:" + stalled.getAddress().getPort()),
                      GGenBackend.CPU);
                  outcome.set(new AssertionError("resolved"));
                } catch (Throwable t) {
                  outcome.set(t);
                }
              });
      requested.await();
      thread.interrupt();
      thread.join();
      assertInstanceOf(InterruptedException.class, outcome.get(), String.valueOf(outcome.get()));
    } finally {
      release.countDown();
      stalled.stop(0);
    }
  }

  @Test
  void theDefaultBinaryDirWithoutAHomeVariableIsUnderUserHome() {
    assertEquals(
        Path.of(System.getProperty("user.home"), ".cache", "ggen", "bin"),
        Binaries.defaultBinaryDir(name -> null));
  }
}
