#include "test.hpp"

#ifdef _WIN32

void register_binaries_cases() {}

#else

#include <arpa/inet.h>
#include <netinet/in.h>
#include <sys/socket.h>
#include <unistd.h>

#include <algorithm>
#include <atomic>
#include <chrono>
#include <csignal>
#include <cstdlib>
#include <map>
#include <mutex>
#include <random>
#include <regex>
#include <thread>

#include "binary.hpp"
#include "sha256.hpp"
#include "support.hpp"

using ggen::json;
namespace fs = std::filesystem;
namespace detail = ggen::detail;

namespace {

const json& fixtures() {
  static const json loaded =
      json::parse(support::read_file(support::root() / "tests" / "conformance" / "binaries.json"));
  return loaded;
}

std::string sha256(const std::string& data) {
  detail::Sha256 digest;
  digest.update(data);
  return digest.hex();
}

std::uint32_t crc32(const std::string& data) {
  std::uint32_t crc = 0xffffffff;
  for (unsigned char c : data) {
    crc ^= c;
    for (int i = 0; i < 8; ++i) crc = (crc >> 1) ^ (0xedb88320 & (0 - (crc & 1)));
  }
  return ~crc;
}

// Raw DEFLATE of `data` as one block of fixed Huffman literals.
std::string deflate_fixed(const std::string& data) {
  std::string out;
  std::uint32_t bits = 0;
  int count = 0;
  auto put = [&](std::uint32_t value, int length) {
    bits |= value << count;
    count += length;
    while (count >= 8) {
      out.push_back(static_cast<char>(bits & 0xff));
      bits >>= 8;
      count -= 8;
    }
  };
  auto code = [&](std::uint32_t value, int length) {
    std::uint32_t reversed = 0;
    for (int i = 0; i < length; ++i) reversed |= ((value >> i) & 1) << (length - 1 - i);
    put(reversed, length);
  };
  put(1, 1);
  put(1, 2);
  for (unsigned char c : data) {
    if (c < 144) {
      code(0x30 + c, 8);
    } else {
      code(0x190 + (c - 144), 9);
    }
  }
  code(0, 7);
  if (count > 0) out.push_back(static_cast<char>(bits & 0xff));
  return out;
}

std::string le(std::uint64_t value, int bytes) {
  std::string out;
  for (int i = 0; i < bytes; ++i) out.push_back(static_cast<char>((value >> (8 * i)) & 0xff));
  return out;
}

struct Entry {
  std::string name;
  std::string data;
  int mode;
};

std::string zip(const std::vector<Entry>& entries) {
  std::string locals;
  std::string central;
  for (const auto& e : entries) {
    auto body = deflate_fixed(e.data);
    auto crc = crc32(e.data);
    auto offset = locals.size();
    locals += le(0x04034b50, 4) + le(20, 2) + le(0, 2) + le(8, 2) + le(0, 4) + le(crc, 4) + le(body.size(), 4) +
              le(e.data.size(), 4) + le(e.name.size(), 2) + le(0, 2) + e.name + body;
    central += le(0x02014b50, 4) + le(0x0314, 2) + le(20, 2) + le(0, 2) + le(8, 2) + le(0, 4) + le(crc, 4) +
               le(body.size(), 4) + le(e.data.size(), 4) + le(e.name.size(), 2) + le(0, 2) + le(0, 2) + le(0, 2) +
               le(0, 2) + le(static_cast<std::uint64_t>(0100000 | e.mode) << 16, 4) + le(offset, 4) + e.name;
  }
  return locals + central + le(0x06054b50, 4) + le(0, 2) + le(0, 2) + le(entries.size(), 2) + le(entries.size(), 2) +
         le(central.size(), 4) + le(locals.size(), 4) + le(0, 2);
}

std::string random_hex(std::size_t length) {
  static std::mt19937 engine{std::random_device{}()};
  std::uniform_int_distribution<int> digit(0, 15);
  std::string out(length, '0');
  for (auto& c : out) c = "0123456789abcdef"[digit(engine)];
  return out;
}

std::string shell_quote(const std::string& text) {
  std::string quoted = "'";
  for (char c : text) quoted += c == '\'' ? std::string("'\\''") : std::string(1, c);
  return quoted + "'";
}

std::string script(const json& binary) {
  std::string lines = "#!/bin/sh\n";
  if (binary.value("probe", false)) lines += "[ $# -eq 0 ] || exit 2\n";
  if (binary.contains("exit")) lines += "exit " + std::to_string(binary["exit"].get<int>()) + "\n";
  json devices = json::array();
  for (const auto& b : binary.value("devices", json::array())) {
    devices.push_back({{"backend", b}, {"index", 0}, {"name", b}, {"memoryTotal", 1}});
  }
  lines += "[ \"$1\" = --version ] && { echo \"ggen " + binary.value("version", std::string(ggen::server_version)) +
           "\"; exit; }\n";
  if (binary.contains("print")) {
    lines += "echo " + shell_quote(binary["print"].get<std::string>()) + "\n";
  } else if (binary.contains("session")) {
    lines += "[ \"$1\" = session ] || exit 2\n";
    for (const auto& line : binary["session"]["start"]) lines += "printf '%s\\n' " + shell_quote(line.dump()) + "\n";
    for (const auto& answer : binary["session"].value("reply", json::array())) {
      lines += "read -r line\n";
      for (const auto& line : answer) lines += "printf '%s\\n' " + shell_quote(line.dump()) + "\n";
    }
  } else {
    lines += "echo '" + json{{"devices", devices}}.dump() + "'\n";
  }
  return lines;
}

// The release server of the cases.
class Release {
 public:
  Release() {
    const auto& f = fixtures();
    for (const auto& [name, binary] : f["binaries"].items()) files_["/binaries/" + name] = script(binary);
    for (const auto& [name, archive] : f["archives"].items()) {
      std::vector<Entry> entries;
      for (const auto& [path, file] : archive.items()) {
        if (file.is_string()) {
          entries.push_back({path, script(f["binaries"][file.get<std::string>()]), 0755});
        } else if (file.contains("text")) {
          entries.push_back({path, file["text"].get<std::string>(), 0644});
        } else {
          entries.push_back({path, random_hex(file["random"].get<std::size_t>()), 0644});
        }
      }
      files_["/archives/" + name + ".zip"] = zip(entries);
    }
    socket_ = ::socket(AF_INET, SOCK_STREAM, 0);
    sockaddr_in address{};
    address.sin_family = AF_INET;
    address.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    ::bind(socket_, reinterpret_cast<sockaddr*>(&address), sizeof address);
    ::listen(socket_, 16);
    socklen_t length = sizeof address;
    ::getsockname(socket_, reinterpret_cast<sockaddr*>(&address), &length);
    base_ = "http://127.0.0.1:" + std::to_string(ntohs(address.sin_port));
    std::thread([this] {
      for (;;) {
        int client = ::accept(socket_, nullptr, nullptr);
        if (client < 0) continue;
        std::thread([this, client] { serve(client); }).detach();
      }
    }).detach();
  }

  const std::string& base() const { return base_; }
  const std::string& file(const std::string& path) const { return files_.at(path); }

  void set_manifest(int status, std::string body = "") {
    std::lock_guard guard(lock_);
    manifest_status_ = status;
    manifest_body_ = std::move(body);
  }

  std::vector<std::string> take_requests() {
    std::lock_guard guard(lock_);
    return std::exchange(requests_, {});
  }

 private:
  void serve(int client) {
    // A client that stops closes the connection while it is written to. macOS raises SIGPIPE on the
    // process, which the mask of this thread does not block.
#if defined(__APPLE__)
    int on = 1;
    ::setsockopt(client, SOL_SOCKET, SO_NOSIGPIPE, &on, sizeof on);
#else
    sigset_t pipe_signal;
    sigemptyset(&pipe_signal);
    sigaddset(&pipe_signal, SIGPIPE);
    pthread_sigmask(SIG_BLOCK, &pipe_signal, nullptr);
#endif
    std::string head;
    char c = 0;
    while (head.find("\r\n\r\n") == std::string::npos && ::read(client, &c, 1) == 1) head += c;
    auto first = head.substr(0, head.find("\r\n"));
    auto path = first.substr(first.find(' ') + 1);
    path = path.substr(0, path.find(' '));
    int status = 404;
    std::string body;
    bool stalled = false;
    {
      std::lock_guard guard(lock_);
      requests_.push_back(path);
      std::smatch match;
      if (path == "/v" + std::string(ggen::server_version) + "/manifest.json") {
        status = manifest_status_;
        body = manifest_body_;
      } else if (std::regex_match(path, match, std::regex("/status/(\\d+)"))) {
        status = std::stoi(match[1]);
      } else if (path.starts_with("/stalled/")) {
        status = 200;
        stalled = true;
        body = files_["/archives/" + path.substr(9)];
      } else if (files_.contains(path)) {
        status = 200;
        body = files_[path];
      }
    }
    std::string response = "HTTP/1.1 " + std::to_string(status) +
                           " X\r\nContent-Length: " + std::to_string(body.size()) + "\r\nConnection: close\r\n\r\n" +
                           body.substr(0, stalled ? body.size() / 2 : body.size());
    for (std::size_t sent = 0; sent < response.size();) {
      auto n = ::write(client, response.data() + sent, response.size() - sent);
      if (n <= 0) break;
      sent += static_cast<std::size_t>(n);
    }
    while (stalled && ::read(client, &c, 1) > 0) {
    }
    ::close(client);
  }

  std::map<std::string, std::string> files_;
  int socket_ = -1;
  std::string base_;
  std::mutex lock_;
  int manifest_status_ = 404;
  std::string manifest_body_;
  std::vector<std::string> requests_;
};

Release& release() {
  static Release server;
  return server;
}

// A `binary_dir` whose cpu backend links to the binary under test, to run `bundle`.
const fs::path& runner_dir() {
  static support::TempDir dir("runner");
  static const fs::path& linked = support::link_binary_dir(dir.path());
  return linked;
}

json entry(const json& spec, const std::string& path) {
  if (spec.is_object() && spec.contains("status")) {
    return {{"url", release().base() + "/status/" + std::to_string(spec["status"].get<int>())},
            {"sha256", std::string(64, '0')},
            {"size", 1}};
  }
  const auto& body = release().file(path);
  auto digest = spec.contains("sha256") ? spec["sha256"].get<std::string>() : sha256(body);
  auto url = spec.contains("stalled") ? "/stalled/" + spec["stalled"].get<std::string>() + ".zip" : path;
  return {{"url", release().base() + url}, {"sha256", digest}, {"size", body.size()}};
}

json manifest(const json& spec) {
  auto platform = detail::platform();
  json archives = json::object();
  for (const auto& [backend, archive] : spec["archives"].items()) {
    auto name = archive.is_string() ? archive.get<std::string>()
                                    : archive.value("archive", archive.value("stalled", std::string()));
    archives[platform + "-" + backend] = entry(archive, "/archives/" + name + ".zip");
  }
  json result{{"version", spec.value("version", std::string(ggen::server_version))}, {"archives", archives}};
  if (spec.contains("probe")) {
    result["probes"] = {{platform, entry(spec["probe"], "/binaries/" + spec["probe"].get<std::string>())}};
  }
  return result;
}

std::string replace_all(std::string text, const std::string& from, const std::string& to) {
  for (auto at = text.find(from); at != std::string::npos; at = text.find(from, at + to.size())) {
    text.replace(at, from.size(), to);
  }
  return text;
}

json substitute(const json& value, const std::string& binary_dir) {
  if (value.is_string()) {
    auto text = replace_all(value.get<std::string>(), "{platform}", detail::platform());
    text = replace_all(text, "{version}", ggen::server_version);
    return replace_all(text, "{binaryDir}", binary_dir);
  }
  if (value.is_array()) {
    json out = json::array();
    for (const auto& v : value) out.push_back(substitute(v, binary_dir));
    return out;
  }
  if (value.is_object()) {
    json out = json::object();
    for (const auto& [k, v] : value.items())
      out[substitute(k, binary_dir).get<std::string>()] = substitute(v, binary_dir);
    return out;
  }
  return value;
}

struct Value {
  std::optional<detail::Resolved> resolved;
  std::optional<std::vector<ggen::Device> > devices;
  std::optional<fs::path> path;
};

class EnvScope {
 public:
  explicit EnvScope(const json& env) {
    for (const auto& [name, value] : env.items()) {
      const char* previous = std::getenv(name.c_str());
      saved_.emplace_back(name, previous ? std::optional<std::string>(previous) : std::nullopt);
      if (value.is_null()) {
        ::unsetenv(name.c_str());
      } else {
        ::setenv(name.c_str(), value.get<std::string>().c_str(), 1);
      }
    }
  }
  ~EnvScope() {
    for (const auto& [name, value] : saved_) {
      if (value) {
        ::setenv(name.c_str(), value->c_str(), 1);
      } else {
        ::unsetenv(name.c_str());
      }
    }
  }

 private:
  std::vector<std::pair<std::string, std::optional<std::string> > > saved_;
};

// What the download progress callback of a step throws.
struct Thrown : ggen::GGenError {
  explicit Thrown(int n) : ggen::GGenError("INTERNAL", "thrown by on_download"), nonce(n) {}
  int nonce;
};

class Sessions {
 public:
  Sessions() = default;
  Sessions(const Sessions&) = delete;
  Sessions& operator=(const Sessions&) = delete;
  ~Sessions() {
    while (!open_.empty()) {
      try {
        open_.back().close();
      } catch (...) {
      }
      open_.pop_back();
    }
  }
  void push(ggen::GGen session) { open_.push_back(std::move(session)); }
  ggen::GGen& last() { return open_.back(); }

 private:
  std::vector<ggen::GGen> open_;
};

void run_step(const json& step, const fs::path& binary_dir, Sessions& sessions) {
  if (step.contains("release")) {
    const auto& r = step["release"];
    if (r.contains("status")) {
      release().set_manifest(r["status"].get<int>());
    } else {
      release().set_manifest(200, manifest(r).dump());
    }
  }
  auto version_dir = binary_dir / ggen::server_version;
  if (step.contains("save")) support::write_file(version_dir / "manifest.json", manifest(step["save"]).dump());
  if (step.contains("write")) {
    for (const auto& [path, text] : step["write"].items())
      support::write_file(binary_dir / path, text.get<std::string>());
  }
  if (step.contains("remove")) fs::remove_all(binary_dir / step["remove"].get<std::string>());
  if (step.contains("age")) {
    for (const auto& [path, seconds] : step["age"].items()) {
      fs::last_write_time(binary_dir / path,
                          fs::file_time_type::clock::now() - std::chrono::seconds(seconds.get<int>()));
    }
  }
  release().take_requests();

  std::vector<ggen::DownloadProgress> reports;
  std::vector<std::chrono::steady_clock::time_point> reported_at;
  detail::ResolveOptions options;
  options.binary_dir = binary_dir;
  options.releases = release().base();
  static int nonces = 0;
  const Thrown thrown(++nonces);
  bool throws = false;
  if (step.contains("resolve")) throws = step["resolve"].value("throw", false);
  if (step.contains("listDevices")) throws = step["listDevices"].value("throw", false);
  options.on_download = [&](const ggen::DownloadProgress& p) {
    if (throws) throw thrown;
    reports.push_back(p);
    reported_at.push_back(std::chrono::steady_clock::now());
  };
  Value value;
  std::exception_ptr error;
  try {
    if (step.contains("resolve")) {
      options.download = step["resolve"].value("download", true);
      options.prune_binaries = step["resolve"].value("pruneBinaries", true);
      if (step["resolve"].contains("idleTimeout")) {
        options.idle_timeout = std::chrono::milliseconds(step["resolve"]["idleTimeout"].get<int>());
      }
      value.resolved = detail::resolve(options, step["resolve"].value("backend", std::string()));
      value.path = value.resolved->path;
    } else if (step.contains("listDevices")) {
      options.download = step["listDevices"].value("download", true);
      value.devices = detail::list_devices(options);
    } else if (step.contains("open")) {
      auto backend = step["open"]["backend"].get<std::string>();
      detail::resolve(options, backend);
      ggen::Options open;
      open.binary_dir = binary_dir;
      open.backend = backend;
      sessions.push(ggen::GGen::open(open));
    } else if (step.contains("instances")) {
      ggen::GGen::instances({.binary_dir = binary_dir});
    } else if (step.contains("run")) {
      const auto& g = step["run"];
      ggen::RunOptions options;
      options.inputs = g["inputs"];
      options.id = g["id"].get<std::string>();
      sessions.last().run(g["kind"].get<std::string>(), options);
    } else if (step.contains("bundle")) {
      const auto& b = step["bundle"];
      support::TempDir models("models");
      ggen::BundleOptions bundle;
      for (const auto& model : b.value("models", json::array())) {
        if (model.is_string()) {
          bundle.models.emplace_back(model.get<std::string>());
        } else {
          bundle.models.emplace_back(model["kind"].get<std::string>(), model.value("components", json(nullptr)));
        }
      }
      bundle.platform = b.value("platform", std::string());
      if (b.contains("backends")) {
        bundle.backends = b["backends"].get<std::vector<std::string> >();
        bundle.binary_dir = binary_dir;
      }
      bundle.model_dirs = {models.path()};
      bundle.verify = b.value("verify", false);
      detail::bundle(bundle,
                     {.binary_dir = runner_dir(), .backend = "cpu", .releases = release().base(), .engine = "fake"});
    } else if (step.contains("defaultBinaryDir")) {
      EnvScope scope(step["defaultBinaryDir"]["env"]);
      value.path = detail::default_binary_dir();
    }
  } catch (...) {
    error = std::current_exception();
  }
  json expect = step.value("expect", json::object());
  if (expect.value("thrown", false)) {
    if (!error) throw t::Failure("no error; expected what on_download threw");
    try {
      std::rethrow_exception(error);
    } catch (const Thrown& e) {
      CHECK_EQ(e.nonce, thrown.nonce);
    }
  } else if (expect.contains("error")) {
    if (!error) throw t::Failure("no error; expected " + expect["error"].dump());
    try {
      std::rethrow_exception(error);
    } catch (const ggen::GGenError& e) {
      CHECK_EQ(e.code(), expect["error"]["code"].get<std::string>());
      if (expect["error"].contains("message")) {
        auto pattern = expect["error"]["message"].get<std::string>();
        if (!std::regex_search(std::string(e.what()), std::regex(pattern))) {
          throw t::Failure(std::string(e.what()) + " does not match " + pattern);
        }
      }
    }
  } else if (error) {
    std::rethrow_exception(error);
  }
  if (expect.contains("backend")) CHECK_EQ(value.resolved->backend, expect["backend"].get<std::string>());
  if (expect.contains("path")) {
    CHECK_EQ(fs::absolute(*value.path).lexically_normal(),
             fs::absolute(expect["path"].get<std::string>()).lexically_normal());
    if (step.contains("resolve")) CHECK(::access(value.path->c_str(), X_OK) == 0);
  }
  if (expect.contains("devices")) {
    std::vector<ggen::Device> devices;
    for (const auto& b : expect["devices"]) devices.push_back({b.get<std::string>(), 0, b.get<std::string>(), 1});
    CHECK(*value.devices == devices);
  }
  if (expect.contains("files")) {
    for (const auto& [path, text] : expect["files"].items()) {
      CHECK_EQ(support::read_file(binary_dir / path), text.get<std::string>());
    }
  }
  if (expect.contains("downloaded")) {
    auto size = static_cast<std::int64_t>(
        release().file("/archives/" + expect["downloaded"].get<std::string>() + ".zip").size());
    CHECK(!reports.empty());
    CHECK_EQ(reports.back().completed, size);
    CHECK_EQ(reports.back().total, size);
  }
  if (expect.value("throttled", false)) {
    CHECK(!reports.empty() && reports.front().completed < reports.front().total);
    for (std::size_t i = 1; i + 1 < reports.size(); ++i) {
      auto gap = std::chrono::duration_cast<std::chrono::milliseconds>(reported_at[i] - reported_at[i - 1]).count();
      if (gap < 250) {
        throw t::Failure("report " + std::to_string(i) + " came " + std::to_string(gap) + " ms after the one before");
      }
    }
  }
  if (expect.contains("requests"))
    CHECK(release().take_requests() == expect["requests"].get<std::vector<std::string> >());
  auto listed = expect.value("entries", json::object());
  for (const auto& [dir, list] : listed.items()) {
    std::vector<std::string> entries;
    std::error_code error;
    for (fs::directory_iterator it(binary_dir / dir, error), end; !error && it != end; it.increment(error)) {
      entries.push_back(it->path().filename().string());
    }
    auto expected = list.get<std::vector<std::string> >();
    std::sort(entries.begin(), entries.end());
    std::sort(expected.begin(), expected.end());
    CHECK(entries == expected);
  }
  if (expect.contains("saved")) {
    CHECK_EQ(json::parse(support::read_file(version_dir / "manifest.json")), manifest(expect["saved"]));
  }
}

void run_case(const json& c) {
  auto platform = detail::platform();
  for (const auto& prefix : c.value("skip", json::array())) {
    if (platform.starts_with(prefix.get<std::string>())) SKIP("not on " + platform);
  }
  support::TempDir dir("binaries");
  release().set_manifest(404);
  Sessions sessions;
  for (const auto& step : c["steps"]) run_step(substitute(step, dir.path().string()), dir.path(), sessions);
}

}  // namespace

void register_binaries_cases() {
  for (const auto& c : fixtures()["cases"]) {
    std::vector<std::string> tags{"posix"};
    for (const auto& step : c["steps"]) {
      if (step.contains("bundle")) {
        tags.push_back("server");
        break;
      }
    }
    t::cases().push_back({"binaries: " + c["name"].get<std::string>(), tags, [c] { run_case(c); }});
  }
}

TEST("a probe whose path has a space runs without arguments", "posix") {
  support::TempDir dir("with space");
  auto probe = dir / "a probe";
  support::write_script(probe, script({{"devices", {"cpu"}}, {"probe", true}}));
  auto devices = detail::probe_devices(probe);
  CHECK_EQ(devices.size(), std::size_t{1});
  CHECK_EQ(devices[0].backend, std::string("cpu"));
}

TEST("a device list that is not valid is BINARY_UNAVAILABLE", "posix") {
  support::TempDir dir("devices");
  auto probe = dir / "probe";
  for (const std::string printed : {"not json", R"({"devices":[{"backend":1,"index":0,"name":"x"}]})", "{}"}) {
    support::write_script(probe, "#!/bin/sh\necho '" + printed + "'\n");
    std::string code;
    try {
      detail::probe_devices(probe);
    } catch (const ggen::GGenError& e) {
      code = e.code();
    }
    CHECK_EQ(code, std::string("BINARY_UNAVAILABLE"));
  }
}

TEST("a saved manifest with invalid UTF-8 is unreadable", "posix") {
  support::TempDir dir("manifest");
  auto entry =
      std::string(R"({"url":"http://a/)") + "\xff" + R"(","sha256":")" + std::string(64, '0') + R"(","size":1})";
  support::write_file(dir / "manifest.json",
                      R"({"version":")" + std::string(ggen::server_version) + R"(","archives":{"x":)" + entry + "}}");
  CHECK(!detail::saved_manifest(dir.path(), ggen::server_version).has_value());
}

TEST("a stop request stops the download", "posix") {
  support::TempDir dir("stall");
  json stalled{{"version", ggen::server_version},
               {"archives",
                {{detail::platform() + "-cpu",
                  {{"url", release().base() + "/stalled/cpu-large.zip"},
                   {"sha256", std::string(64, '0')},
                   {"size", 1000000}}}}}};
  support::write_file(dir / ggen::server_version / "manifest.json", stalled.dump());
  std::stop_source stop;
  detail::ResolveOptions options;
  options.binary_dir = dir.path();
  options.releases = release().base();
  options.stop = stop.get_token();
  options.on_download = [&](const ggen::DownloadProgress&) { stop.request_stop(); };
  auto started = std::chrono::steady_clock::now();
  bool stopped = false;
  try {
    detail::resolve(options, "cpu");
  } catch (const detail::Stopped&) {
    stopped = true;
  }
  CHECK(stopped);
  CHECK(std::chrono::steady_clock::now() - started < std::chrono::seconds(10));
  std::vector<std::string> entries;
  for (const auto& e : fs::directory_iterator(dir / ggen::server_version)) {
    entries.push_back(e.path().filename().string());
  }
  CHECK(entries == std::vector<std::string>{"manifest.json"});
}

#endif
