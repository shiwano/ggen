#include "binary.hpp"

#include <algorithm>
#include <cctype>
#include <chrono>
#include <fstream>
#include <sstream>

#include "process.hpp"
#include "sha256.hpp"
#include "util.hpp"
#include "zip.hpp"

namespace fs = std::filesystem;

namespace ggen::detail {

namespace {

const std::vector<std::string> AUTO_ORDER{"cuda", "rocm", "vulkan", "cpu"};
const std::vector<std::string> BACKENDS{"cpu", "cuda", "rocm", "vulkan", "metal"};
constexpr const char* MANIFEST = "manifest.json";
constexpr const char* ARCHIVE_DIGEST = ".archive-sha256";
constexpr auto DOWNLOAD_INTERVAL = std::chrono::milliseconds(250);
constexpr auto ABANDONED = std::chrono::hours(1);

struct ManifestError : std::runtime_error {
  using std::runtime_error::runtime_error;
};

GGenError unavailable(const std::string& message) { return GGenError("BINARY_UNAVAILABLE", message); }

bool contains(const std::vector<std::string>& list, const std::string& value) {
  return std::find(list.begin(), list.end(), value) != list.end();
}

bool present(const fs::path& path) {
  std::error_code error;
  return fs::exists(path, error);
}

std::string lower(std::string text) {
  for (auto& c : text) c = static_cast<char>(std::tolower(static_cast<unsigned char>(c)));
  return text;
}

std::string strip(const std::string& text) {
  auto begin = text.find_first_not_of(" \t\r\n");
  if (begin == std::string::npos) return {};
  return text.substr(begin, text.find_last_not_of(" \t\r\n") - begin + 1);
}

json parse_manifest(const std::string& text, const std::string& origin) {
  json manifest = json::parse(text, nullptr, false);
  if (manifest.is_discarded()) throw ManifestError(origin + ": not JSON");
  auto is_map = [](const json& value) { return value.is_object(); };
  if (!manifest.is_object() || !manifest.contains("version") || !manifest["version"].is_string() ||
      !manifest.contains("archives") || !is_map(manifest["archives"]) ||
      (manifest.contains("probes") && !manifest["probes"].is_null() && !is_map(manifest["probes"]))) {
    throw ManifestError(origin + ": not a manifest");
  }
  auto is_digest = [](const std::string& text) {
    return text.size() == 64 &&
           std::all_of(text.begin(), text.end(), [](char c) { return std::isxdigit(static_cast<unsigned char>(c)); });
  };
  auto is_url = [](const std::string& text) { return text.starts_with("http://") || text.starts_with("https://"); };
  auto check = [&](const json& entries) {
    for (const auto& [key, entry] : entries.items()) {
      bool valid = entry.is_object() && entry.contains("sha256") && entry["sha256"].is_string() &&
                   entry.contains("url") && entry["url"].is_string() && entry.contains("size") &&
                   entry["size"].is_number() && entry["size"].get<double>() > 0 &&
                   is_digest(entry["sha256"].get<std::string>()) && is_url(entry["url"].get<std::string>());
      if (!valid) throw ManifestError(origin + ": invalid entry " + key);
    }
  };
  check(manifest["archives"]);
  if (manifest.contains("probes") && manifest["probes"].is_object()) check(manifest["probes"]);
  return manifest;
}

bool readable(const std::string& text) {
  try {
    parse_manifest(text, MANIFEST);
    return true;
  } catch (const ManifestError&) {
    return false;
  }
}

const json* entry_of(const json& manifest, const char* section, const std::string& key) {
  if (!manifest.contains(section) || !manifest[section].is_object()) return nullptr;
  auto& entries = manifest[section];
  auto found = entries.find(key);
  return found == entries.end() ? nullptr : &*found;
}

std::string url_of(const json& entry) { return entry["url"].get<std::string>(); }

std::string sha256_of(const json& entry) { return lower(entry["sha256"].get<std::string>()); }

// Turns a failure to read or write `binary_dir` into `BINARY_UNAVAILABLE`.
template <typename F>
auto io_unavailable(const fs::path& binary_dir, F&& body) {
  try {
    return body();
  } catch (const std::system_error& e) {
    throw unavailable(to_utf8(binary_dir) + ": " + e.what());
  }
}

// What `on_download` threw, which ends the resolution as it is. No `catch (const std::exception&)` catches it.
struct HandlerFailure {
  std::exception_ptr thrown;
};

template <typename F>
auto handler_errors(F&& body) {
  try {
    return body();
  } catch (const HandlerFailure& failure) {
    std::rethrow_exception(failure.thrown);
  }
}

template <typename F>
void entry_unavailable(const json& entry, F&& body) {
  try {
    body();
  } catch (const GGenError&) {
    throw;
  } catch (const Stopped&) {
    throw;
  } catch (const std::exception& e) {
    throw unavailable(url_of(entry) + ": " + e.what());
  }
}

std::string get_text(const std::string& url, std::stop_token stop) {
  std::string text;
  http_get(url, [&](std::string_view chunk) { text.append(chunk); }, stop);
  return text;
}

// Writes `text` as `<binary_dir>/manifest.json` unless a readable one is there.
void save(const fs::path& binary_dir, const std::string& text) {
  auto path = binary_dir / MANIFEST;
  auto current = read_text(path);
  if (current && readable(*current)) return;
  fs::create_directories(binary_dir);
  write_atomically(path, text);
}

// The manifest of `release`, saved as `<binary_dir>/manifest.json` when none is there.
json release_manifest(const fs::path& binary_dir, const std::string& release, const std::string& releases,
                      std::stop_token stop) {
  auto url = releases + "/v" + release + "/" + MANIFEST;
  std::string text;
  json manifest;
  try {
    text = get_text(url, stop);
    manifest = parse_manifest(text, url);
    if (manifest["version"] != release) {
      throw ManifestError("version " + manifest["version"].get<std::string>() + ", expected " + release);
    }
  } catch (const Stopped&) {
    throw;
  } catch (const std::exception& e) {
    throw unavailable(url + ": " + e.what());
  }
  save(binary_dir, text);
  saved_manifest(binary_dir, release);
  return manifest;
}

std::string run(const fs::path& binary, const std::vector<std::string>& args, std::stop_token stop) {
  auto command = command_line(binary, args);
  auto captured = run_command(command, binary, args, stop);
  if (!captured.status.success()) throw exit_error(command, captured.status, captured.err);
  return captured.out;
}

void check_version(const fs::path& binary, const std::string& release, std::stop_token stop) {
  std::istringstream words(run(binary, {"--version"}, stop));
  std::string actual;
  for (std::string word; words >> word;) actual = word;
  if (actual == release) return;
  throw unavailable(to_utf8(binary) + " is ggen " + actual + ", not " + release + "; use another binary_dir");
}

std::vector<Device> parse_devices(const std::string& text) {
  try {
    auto parsed = json::parse(text);
    std::vector<Device> devices;
    for (const auto& d : parsed.at("devices")) {
      Device device;
      device.backend = d.at("backend").get<std::string>();
      device.index = d.at("index").get<int>();
      device.name = d.at("name").get<std::string>();
      if (d.contains("memoryTotal") && d["memoryTotal"].is_number()) {
        device.memory_total = d["memoryTotal"].get<std::int64_t>();
      }
      devices.push_back(std::move(device));
    }
    return devices;
  } catch (const json::exception& e) {
    throw unavailable(std::string("the device list is not valid: ") + e.what());
  }
}

std::vector<Device> devices_of(const fs::path& binary, std::stop_token stop) {
  return parse_devices(run(binary, {"devices"}, stop));
}

fs::path probe_path(const fs::path& binary_dir, const json& entry) {
  return binary_dir / (platform() + "-probe") / (sha256_of(entry) + (is_windows() ? ".exe" : ""));
}

void make_executable(const fs::path& path) {
  if (is_windows()) return;
  using fs::perms;
  fs::permissions(path,
                  perms::owner_all | perms::group_read | perms::group_exec | perms::others_read | perms::others_exec,
                  fs::perm_options::replace);
}

void fetch_archive(const json& entry, const fs::path& path, std::chrono::milliseconds idle_timeout,
                   std::stop_token stop, const std::function<void(std::int64_t)>& progress) {
  std::ofstream file(path, std::ios::binary | std::ios::trunc);
  if (!file) throw std::runtime_error("cannot write " + to_utf8(path));
  Sha256 digest;
  std::int64_t completed = 0;
  std::optional<std::chrono::steady_clock::time_point> reported;
  std::int64_t reported_bytes = 0;
  http_get(
      url_of(entry),
      [&](std::string_view chunk) {
        digest.update(chunk);
        file.write(chunk.data(), static_cast<std::streamsize>(chunk.size()));
        if (!file) throw std::runtime_error("cannot write " + to_utf8(path));
        completed += static_cast<std::int64_t>(chunk.size());
        auto now = std::chrono::steady_clock::now();
        if (progress && (!reported || now - *reported >= DOWNLOAD_INTERVAL)) {
          reported = now;
          reported_bytes = completed;
          progress(completed);
        }
      },
      stop, idle_timeout);
  if (progress && reported_bytes != completed) progress(completed);
  file.close();
  if (!file) throw std::runtime_error("cannot write " + to_utf8(path));
  auto actual = digest.hex();
  if (actual == sha256_of(entry)) return;
  throw unavailable(url_of(entry) + ": SHA-256 " + actual + " does not match " + entry["sha256"].get<std::string>());
}

fs::path ensure_probe(const fs::path& binary_dir, const json& entry, std::chrono::milliseconds idle_timeout,
                      std::stop_token stop) {
  auto path = probe_path(binary_dir, entry);
  if (present(path)) return path;
  auto dir = path.parent_path();
  fs::create_directories(dir);
  auto temp = dir / ("." + random_uuid());
  try {
    entry_unavailable(entry, [&] { fetch_archive(entry, temp, idle_timeout, stop, nullptr); });
    make_executable(temp);
    std::error_code error;
    fs::rename(temp, path, error);
    if (error && !present(path)) throw fs::filesystem_error("rename", temp, path, error);
  } catch (...) {
    std::error_code ignored;
    fs::remove(temp, ignored);
    throw;
  }
  return path;
}

std::vector<Device> probe_with(const fs::path& binary_dir, const json& entry, std::chrono::milliseconds idle_timeout,
                               std::stop_token stop) {
  return probe_devices(ensure_probe(binary_dir, entry, idle_timeout, stop), stop);
}

void place(const fs::path& extracted, const fs::path& dest, const fs::path& binary_dir, const std::string& backend,
           const json& entry) {
  std::error_code error;
  fs::rename(extracted, dest, error);
  if (!error) return;
  if (!present(executable(binary_dir, backend))) {
    throw unavailable(to_utf8(dest) + " exists without the ggen executable; remove it (" + error.message() + ")");
  }
  auto recorded = read_text(dest / ARCHIVE_DIGEST);
  if (recorded && lower(strip(*recorded)) == sha256_of(entry)) return;
  throw unavailable(to_utf8(dest) + " holds another archive than " + url_of(entry) + "; remove it");
}

void install(const json& source, const fs::path& binary_dir, const std::string& backend,
             const std::function<void(const DownloadProgress&)>& on_download, std::chrono::milliseconds idle_timeout,
             std::stop_token stop) {
  auto key = platform() + "-" + backend;
  const json* entry = entry_of(source, "archives", key);
  if (entry == nullptr) {
    throw unavailable("no archive for " + key + " in the manifest of " + source["version"].get<std::string>());
  }
  auto dest = binary_dir / key;
  fs::create_directories(binary_dir);
  auto temp = binary_dir / ("." + key + "-" + random_uuid());
  fs::create_directory(temp);
  try {
    auto archive = temp / "archive.zip";
    auto total = (*entry)["size"].get<std::int64_t>();
    entry_unavailable(*entry, [&] {
      fetch_archive(*entry, archive, idle_timeout, stop, [&](std::int64_t completed) {
        if (!on_download) return;
        try {
          on_download(DownloadProgress{backend, completed, total});
        } catch (...) {
          throw HandlerFailure{std::current_exception()};
        }
      });
      extract(archive, temp / key);
    });
    if (!present(executable(temp, backend))) {
      throw unavailable(url_of(*entry) + ": no ggen executable in the archive");
    }
    make_executable(executable(temp, backend));
    write_atomically(temp / key / ARCHIVE_DIGEST, sha256_of(*entry) + "\n");
    place(temp / key, dest, binary_dir, backend, *entry);
  } catch (...) {
    std::error_code ignored;
    fs::remove_all(temp, ignored);
    throw;
  }
  std::error_code ignored;
  fs::remove_all(temp, ignored);
}

bool is_digit(char c) { return c >= '0' && c <= '9'; }

// `<major>.<minor>.<patch>`, optionally followed by `-` or `+` and ASCII letters, digits, `.`, `-` and `+`.
bool is_version(const std::string& name) {
  std::size_t i = 0;
  for (int part = 0; part < 3; ++part) {
    if (part > 0 && (i >= name.size() || name[i++] != '.')) return false;
    auto start = i;
    while (i < name.size() && is_digit(name[i])) ++i;
    if (i == start) return false;
  }
  if (i == name.size()) return true;
  if ((name[i] != '-' && name[i] != '+') || i + 1 == name.size()) return false;
  return std::all_of(name.begin() + static_cast<std::ptrdiff_t>(i) + 1, name.end(), [](char c) {
    return is_digit(c) || (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || c == '.' || c == '-' || c == '+';
  });
}

// Removes the directories of the other versions in `root`, ignoring a failure to remove one.
void prune_versions(const fs::path& root, const std::string& keep) {
  std::error_code error;
  std::vector<fs::path> others;
  for (fs::directory_iterator it(root, error), end; !error && it != end; it.increment(error)) {
    auto name = to_utf8(it->path().filename());
    std::error_code ignored;
    if (name != keep && is_version(name) && fs::is_directory(it->symlink_status(ignored))) {
      others.push_back(it->path());
    }
  }
  for (const auto& other : others) {
    std::error_code ignored;
    fs::remove_all(other, ignored);
  }
}

// Removes the temporary directories of downloads to `binary_dir` that wrote nothing for an hour, ignoring a failure.
void remove_abandoned(const fs::path& binary_dir, const std::string& platform) {
  std::error_code error;
  std::vector<fs::path> abandoned;
  for (fs::directory_iterator it(binary_dir, error), end; !error && it != end; it.increment(error)) {
    std::error_code failed;
    if (!to_utf8(it->path().filename()).starts_with("." + platform + "-") ||
        !fs::is_directory(it->symlink_status(failed))) {
      continue;
    }
    auto last = fs::last_write_time(it->path(), failed);
    if (failed) continue;
    auto archive = fs::last_write_time(it->path() / "archive.zip", failed);
    if (!failed) last = std::max(last, archive);
    if (fs::file_time_type::clock::now() - last > ABANDONED) abandoned.push_back(it->path());
  }
  for (const auto& path : abandoned) {
    std::error_code ignored;
    fs::remove_all(path, ignored);
  }
}

std::string join(const std::vector<std::string>& parts, const std::string& separator) {
  std::string joined;
  for (std::size_t i = 0; i < parts.size(); ++i) joined += (i ? separator : "") + parts[i];
  return joined;
}

// Chooses the backend and makes its binary ready, for one call.
// A program that lists the devices.
struct Lister {
  std::string name;
  std::function<std::vector<Device>()> list;
};

struct ListerFailure {
  std::string name;
  std::exception_ptr error;
};

struct Listed {
  std::string name;
  std::vector<Device> devices;
};

// The devices of the first of `listers` that runs. `failures` gets those before it.
std::optional<Listed> first_devices(const std::vector<Lister>& listers, std::vector<ListerFailure>& failures) {
  for (const auto& [name, list] : listers) {
    try {
      return Listed{name, list()};
    } catch (const Stopped&) {
      throw;
    } catch (const std::exception&) {
      failures.push_back({name, std::current_exception()});
    }
  }
  return std::nullopt;
}

std::string describe(const std::vector<ListerFailure>& failures) {
  std::vector<std::string> messages;
  for (const auto& [name, error] : failures) {
    try {
      std::rethrow_exception(error);
    } catch (const std::exception& e) {
      messages.push_back(name + ": " + e.what());
    }
  }
  return join(messages, "; ");
}

class Resolver {
 public:
  explicit Resolver(const ResolveOptions& options)
      : version_(server_version),
        root_(options.binary_dir.empty() ? default_binary_dir() : options.binary_dir),
        binary_dir_(root_ / version_),
        prune_binaries_(options.prune_binaries),
        download_(options.download),
        on_download_(options.on_download),
        releases_(options.releases),
        idle_timeout_(options.idle_timeout),
        stop_(options.stop),
        platform_(platform()) {}

  Resolved resolve(std::string backend) {
    return io_unavailable(binary_dir_, [&] { return choose(std::move(backend)); });
  }

  fs::path ensure_backend(const std::string& backend) {
    auto path = executable(binary_dir_, backend);
    auto key = platform_ + "-" + backend;
    if (present(path)) {
      auto local = known();
      const json* entry = local ? entry_of(*local, "archives", key) : nullptr;
      auto recorded = read_text(binary_dir_ / key / ARCHIVE_DIGEST);
      if (entry == nullptr || !recorded) {
        check_version(path, version_, stop_);
      } else if (lower(strip(*recorded)) != sha256_of(*entry)) {
        throw unavailable(to_utf8(binary_dir_ / key) + " holds another archive than the manifest of " + version_ +
                          "; remove it");
      }
      return path;
    }
    if (!download_) throw unavailable(to_utf8(path) + " not found and download is false");
    auto local = known();
    const json& source = local && entry_of(*local, "archives", key) ? *local : merged();
    install(source, binary_dir_, backend, on_download_, idle_timeout_, stop_);
    if (prune_binaries_) prune_versions(root_, version_);
    return path;
  }

 private:
  struct Chosen {
    std::string backend;
    bool missing = false;
  };

  Resolved choose(std::string backend) {
    if (download_) remove_abandoned(binary_dir_, platform_);
    if (backend.empty() || backend == "auto") {
      Chosen chosen;
      try {
        chosen = detect(false);
      } catch (const Stopped&) {
        throw;
      } catch (const std::exception&) {
        if (!download_) throw;
        chosen = detect(true);
      }
      if (chosen.missing) {
        merged();
        chosen = detect(true);
      }
      backend = chosen.backend;
    } else if (!contains(BACKENDS, backend)) {
      throw GGenError("INPUT_INVALID", "backend: one of auto, " + join(BACKENDS, ", "), "backend");
    }
    return Resolved{ensure_backend(backend), backend};
  }

  std::optional<json> known() { return saved_manifest(binary_dir_, version_); }

  const json& merged() {
    if (!merged_) {
      auto release = release_manifest(binary_dir_, version_, releases_, stop_);
      auto saved = known();
      json archives = release["archives"];
      json probes = release.contains("probes") && release["probes"].is_object() ? release["probes"] : json::object();
      if (saved) {
        for (auto& [key, value] : (*saved)["archives"].items()) archives[key] = value;
        if (saved->contains("probes") && (*saved)["probes"].is_object()) {
          for (auto& [key, value] : (*saved)["probes"].items()) probes[key] = value;
        }
      }
      merged_ = json{{"version", version_}, {"archives", archives}, {"probes", probes}};
    }
    return *merged_;
  }

  std::vector<std::string> installed() {
    std::vector<std::string> found;
    std::error_code error;
    auto prefix = platform_ + "-";
    for (fs::directory_iterator it(binary_dir_, error), end; !error && it != end; it.increment(error)) {
      auto name = to_utf8(it->path().filename());
      if (!name.starts_with(prefix)) continue;
      auto backend = name.substr(prefix.size());
      if (contains(BACKENDS, backend) && present(executable(binary_dir_, backend))) found.push_back(backend);
    }
    return found;
  }

  // The manifest `auto` chooses with, whether the release's was asked for, and why it is missing.
  struct Source {
    std::optional<json> manifest;
    bool consulted = false;
    std::string unreachable;
  };

  bool has_archive(const Source& source, const std::string& backend) const {
    return source.manifest && entry_of(*source.manifest, "archives", platform_ + "-" + backend) != nullptr;
  }

  Chosen detect(bool remote) {
    if (platform_ == "darwin-arm64") return {"metal"};
    auto installed = this->installed();
    auto source = find_source(remote, installed);
    auto candidates = this->candidates(source, installed);
    bool settled = source.consulted || !download_;
    if (settled && candidates == std::vector<std::string>{"cpu"}) return {"cpu"};

    std::vector<ListerFailure> failures;
    if (auto listed = first_devices(listers(source, candidates, installed), failures)) {
      auto lists = [&](const std::string& b) {
        return std::any_of(listed->devices.begin(), listed->devices.end(),
                           [&](const Device& device) { return device.backend == b; });
      };
      auto chosen = std::find_if(candidates.begin(), candidates.end(), lists);
      if (chosen != candidates.end()) {
        auto rank = std::find(AUTO_ORDER.begin(), AUTO_ORDER.end(), *chosen);
        return {*chosen, !settled && std::any_of(AUTO_ORDER.begin(), rank, lists)};
      }
      auto none = unavailable("none of " + join(candidates, ", ") + " has a device");
      failures.push_back({listed->name, std::make_exception_ptr(none)});
    }
    throw unavailable("no ggen backend for " + platform_ + " runs here (" + describe(failures) + ")");
  }

  Source find_source(bool remote, const std::vector<std::string>& installed) {
    if (!download_) return {};
    auto saved = known();
    bool any_installed =
        std::any_of(AUTO_ORDER.begin(), AUTO_ORDER.end(), [&](const std::string& b) { return contains(installed, b); });
    if (!remote && (saved || any_installed)) return {saved, false, ""};
    try {
      return {merged(), true, ""};
    } catch (const Stopped&) {
      throw;
    } catch (const std::exception& e) {
      return {std::nullopt, true, std::string(" (") + e.what() + ")"};
    }
  }

  // The backends that are installed or have an archive, best first.
  std::vector<std::string> candidates(const Source& source, const std::vector<std::string>& installed) const {
    std::vector<std::string> found;
    for (const auto& b : AUTO_ORDER) {
      if (contains(installed, b) || has_archive(source, b)) found.push_back(b);
    }
    if (!found.empty()) return found;
    auto where = download_ ? to_utf8(binary_dir_) + " or the manifest of " + version_ : to_utf8(binary_dir_);
    throw unavailable("no ggen binary for " + platform_ + " in " + where + source.unreachable);
  }

  // The candidates' binaries, cpu's first, then the installed ones. `ggen-probe` stands in for those not installed.
  std::vector<Lister> listers(const Source& source, std::vector<std::string> order,
                              const std::vector<std::string>& installed) {
    std::stable_sort(order.begin(), order.end(), [&](const std::string& a, const std::string& b) {
      auto rank = [&](const std::string& backend) {
        return backend == "cpu" ? 0 : contains(installed, backend) ? 1 : 2;
      };
      return rank(a) < rank(b);
    });
    const json* probe = source.manifest ? entry_of(*source.manifest, "probes", platform_) : nullptr;
    std::vector<Lister> found;
    for (const auto& b : order) {
      if (!probe || contains(installed, b)) {
        found.push_back({b, [this, b] { return devices_of(ensure_backend(b), stop_); }});
      }
    }
    if (probe && found.size() < order.size()) {
      found.push_back(
          {"ggen-probe", [this, entry = *probe] { return probe_with(binary_dir_, entry, idle_timeout_, stop_); }});
    }
    return found;
  }

  std::string version_;
  fs::path root_;
  fs::path binary_dir_;
  bool prune_binaries_;
  bool download_;
  std::function<void(const DownloadProgress&)> on_download_;
  std::string releases_;
  std::chrono::milliseconds idle_timeout_;
  std::stop_token stop_;
  std::string platform_;
  std::optional<json> merged_;
};

// The binary of `backend`, resolved on its own.
Lister resolved_lister(ResolveOptions options, const std::string& backend, bool download) {
  options.download = download;
  return {backend, [options, backend] { return devices_of(Resolver(options).resolve(backend).path, options.stop); }};
}

// What lists the devices when no installed binary does. `options.binary_dir` is resolved.
std::vector<Lister> downloaded_listers(const ResolveOptions& options, const std::string& fallback,
                                       const std::vector<std::string>& installed) {
  std::string release = server_version;
  auto binary_dir = options.binary_dir / release;
  std::optional<json> source;
  try {
    source = saved_manifest(binary_dir, release);
  } catch (const std::exception&) {
  }
  if (!source && options.download) {
    try {
      source = release_manifest(binary_dir, release, options.releases, options.stop);
    } catch (const Stopped&) {
      throw;
    } catch (const std::exception&) {
    }
  }
  if (const json* probe = source ? entry_of(*source, "probes", platform()) : nullptr) {
    if (!options.download && !present(probe_path(binary_dir, *probe))) return {};
    return {{"ggen-probe", [options, binary_dir, entry = *probe] {
               return probe_with(binary_dir, entry, options.idle_timeout, options.stop);
             }}};
  }
  if (!options.download || contains(installed, fallback)) return {};
  return {resolved_lister(options, fallback, true)};
}

std::vector<Device> find_devices(ResolveOptions options, const fs::path& root) {
  options.binary_dir = root;
  auto binary_dir = root / server_version;
  auto fallback = relay_backend();
  std::vector<std::string> installed;
  if (present(executable(binary_dir, fallback))) installed.push_back(fallback);
  for (const auto& b : BACKENDS) {
    if (b != fallback && present(executable(binary_dir, b))) installed.push_back(b);
  }
  std::vector<Lister> local;
  for (const auto& b : installed) local.push_back(resolved_lister(options, b, false));

  std::vector<ListerFailure> failures;
  if (auto listed = first_devices(local, failures)) return listed->devices;
  if (auto listed = first_devices(downloaded_listers(options, fallback, installed), failures)) return listed->devices;
  if (failures.empty()) {
    throw unavailable("no ggen binary for " + platform() + " in " + to_utf8(binary_dir) + " and download is false");
  }
  std::string code = "BINARY_UNAVAILABLE";
  try {
    std::rethrow_exception(failures.back().error);
  } catch (const GGenError& e) {
    if (failures.size() == 1) throw;
    code = e.code();
  } catch (const std::exception&) {
    if (failures.size() == 1) throw;
  }
  throw GGenError(code, describe(failures));
}

}  // namespace

std::string platform() {
#if defined(_WIN32) && (defined(_M_X64) || defined(__x86_64__))
  return "windows-x86_64";
#elif defined(_WIN32) && (defined(_M_ARM64) || defined(__aarch64__))
  return "windows-arm64";
#elif defined(__APPLE__) && defined(__aarch64__)
  return "darwin-arm64";
#elif defined(__APPLE__) && defined(__x86_64__)
  return "darwin-x86_64";
#elif defined(__linux__) && defined(__x86_64__)
  return "linux-x86_64";
#elif defined(__linux__) && defined(__aarch64__)
  return "linux-arm64";
#else
  throw unavailable("unsupported platform");
#endif
}

std::string relay_backend() { return platform() == "darwin-arm64" ? "metal" : "cpu"; }

fs::path default_binary_dir() {
  if (auto set = env("GGEN_BINARY_DIR")) return from_utf8(*set);
  fs::path base;
  if (auto xdg = env("XDG_CACHE_HOME")) {
    base = from_utf8(*xdg);
  } else if (auto home = env(is_windows() ? "USERPROFILE" : "HOME")) {
    base = from_utf8(*home) / ".cache";
  } else {
    throw unavailable("no home directory for the default binary_dir");
  }
  return base / "ggen" / "bin";
}

fs::path executable(const fs::path& binary_dir, const std::string& backend) {
  return binary_dir / (platform() + "-" + backend) / "bin" / (is_windows() ? "ggen.exe" : "ggen");
}

std::optional<json> saved_manifest(const fs::path& binary_dir, const std::string& release) {
  auto path = binary_dir / MANIFEST;
  auto text = read_text(path);
  if (!text || !readable(*text)) return std::nullopt;
  auto manifest = parse_manifest(*text, to_utf8(path));
  if (manifest["version"] != release) {
    throw unavailable(to_utf8(binary_dir) + " holds the binaries of ggen " + manifest["version"].get<std::string>() +
                      ", not " + release + "; use another binary_dir");
  }
  return manifest;
}

std::string command_line(const fs::path& binary, const std::vector<std::string>& args) {
  auto command = to_utf8(binary);
  for (const auto& a : args) command += " " + a;
  return command;
}

Captured run_command(const std::string& command, const fs::path& binary, const std::vector<std::string>& args,
                     std::stop_token stop, const Env& env) {
  if (stop.stop_requested()) throw Stopped();
  Captured captured;
  try {
    captured = capture(binary, args, stop, env);
  } catch (const std::system_error& e) {
    throw GGenError("PROCESS_EXITED", command + ": " + e.what());
  }
  if (stop.stop_requested()) throw Stopped();
  return captured;
}

std::vector<Device> probe_devices(const fs::path& probe, std::stop_token stop) {
  return parse_devices(run(probe, {}, stop));
}

void place_binaries(const ResolveOptions& runner, const std::string& backend, const std::string& platform,
                    const std::vector<std::string>& backends, const fs::path& binary_dir) {
  std::vector<std::string> args{"bundle", "--binary-dir", to_utf8(binary_dir), "--platform", platform};
  for (const auto& b : backends) args.insert(args.end(), {"--backend", b});
  args.insert(args.end(), {"--manifest", runner.releases + "/v" + server_version + "/" + MANIFEST});
  auto path = Resolver(runner).resolve(backend).path;
  auto command = to_utf8(path) + " bundle";
  auto captured = run_command(command, path, args, runner.stop);
  if (captured.status.success()) return;
  std::string last = command + " exited" + captured.status.describe();
  std::istringstream lines(captured.err);
  for (std::string line; std::getline(lines, line);) {
    auto stripped = strip(line);
    if (!stripped.empty()) last = stripped;
  }
  if (last.starts_with("Error: ")) last = last.substr(7);
  throw GGenError("BINARY_UNAVAILABLE", last, std::nullopt, {}, captured.err);
}

Resolved resolve(const ResolveOptions& options, std::string backend) {
  return handler_errors([&] { return Resolver(options).resolve(std::move(backend)); });
}

std::vector<Device> list_devices(const ResolveOptions& options) {
  auto root = options.binary_dir.empty() ? default_binary_dir() : options.binary_dir;
  return handler_errors(
      [&] { return io_unavailable(root / server_version, [&] { return find_devices(options, root); }); });
}

}  // namespace ggen::detail
