#pragma once

#include <chrono>
#include <filesystem>
#include <functional>
#include <optional>
#include <stop_token>
#include <string>
#include <vector>

#include "ggen/ggen.hpp"
#include "http.hpp"
#include "process.hpp"

namespace ggen::detail {

inline constexpr const char* RELEASES = "https://github.com/shiwano/ggen/releases/download";

struct Resolved {
  std::filesystem::path path;
  std::string backend;
};

struct ResolveOptions {
  std::filesystem::path binary_dir;
  bool prune_binaries = true;
  bool download = true;
  std::function<void(const DownloadProgress&)> on_download;
  // The base URL of the releases.
  std::string releases = RELEASES;
  std::chrono::milliseconds idle_timeout = IDLE_TIMEOUT;
  std::stop_token stop;
};

std::string platform();
// A relay runs no engine; the binary is the platform's lightest.
std::string relay_backend();
std::filesystem::path default_binary_dir();
std::filesystem::path executable(const std::filesystem::path& binary_dir, const std::string& backend);

// Returns the `ggen` executable of `backend`, empty or `auto` to choose one, downloading it
// unless `download` is false.
Resolved resolve(const ResolveOptions& options, std::string backend);
// `ggen devices`, run by the first binary in `<binary_dir>/<server_version>` that runs, the fallback's first, else
// by `ggen-probe`, else, when the manifest has none for the platform,
// by the downloaded fallback: Metal on macOS arm64, CPU elsewhere.
std::vector<Device> list_devices(const ResolveOptions& options);

// `<binary_dir>/manifest.json`, unless it is absent or unreadable; one of another version is
// refused.
std::optional<json> saved_manifest(const std::filesystem::path& binary_dir, const std::string& release);
// `ggen bundle`, run by the binary of `backend` that `runner` resolves, with the release manifest of
// this version.
void place_binaries(const ResolveOptions& runner, const std::string& backend, const std::string& platform,
                    const std::vector<std::string>& backends, const std::filesystem::path& binary_dir);

// The binary that runs `GGen::bundle`.
struct BundleRunner {
  std::filesystem::path binary_dir;
  std::string backend;
  std::string releases = RELEASES;
  std::string engine;
};

void bundle(BundleOptions options, const BundleRunner& runner);

// `binary` and `args` as errors name them.
std::string command_line(const std::filesystem::path& binary, const std::vector<std::string>& args);
// Runs `binary`, named `command` in errors, to its exit. Throws `PROCESS_EXITED` when it does not start and
// `Stopped` on a stop request.
Captured run_command(const std::string& command, const std::filesystem::path& binary,
                     const std::vector<std::string>& args, std::stop_token stop, const Env& env = {});

std::vector<Device> probe_devices(const std::filesystem::path& probe, std::stop_token stop = {});

}  // namespace ggen::detail
