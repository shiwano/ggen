#include "support.hpp"

#include <algorithm>
#include <fstream>
#include <sstream>

#include "binary.hpp"
#include "sha256.hpp"
#include "test.hpp"
#include "util.hpp"

namespace support {

fs::path root() { return fs::path(GGEN_ROOT); }

fs::path binary() {
  if (auto bin = ggen::detail::env("GGEN_BIN")) return ggen::detail::from_utf8(*bin);
  return root() / "target" / "debug" / (ggen::detail::is_windows() ? "ggen.exe" : "ggen");
}

fs::path media(const std::string& name) { return root() / "tests" / "conformance" / "media" / name; }

std::string read_file(const fs::path& path) {
  auto text = ggen::detail::read_text(path);
  if (!text) throw std::runtime_error("cannot read " + path.string());
  return *text;
}

void write_file(const fs::path& path, const std::string& text) {
  fs::create_directories(path.parent_path());
  std::ofstream(path, std::ios::binary | std::ios::trunc) << text;
}

void write_script(const fs::path& path, const std::string& text) {
  write_file(path, text);
  fs::permissions(path, fs::perms::owner_all | fs::perms::group_read | fs::perms::group_exec | fs::perms::others_read |
                            fs::perms::others_exec);
}

TempDir::TempDir(const std::string& prefix)
    : path_(fs::temp_directory_path() / ("ggen-" + prefix + "-" + ggen::detail::random_uuid())) {
  fs::create_directories(path_);
}

TempDir::~TempDir() {
  std::error_code ignored;
  fs::remove_all(path_, ignored);
}

fs::path link_binary_dir(const fs::path& dir) {
  auto platform = ggen::detail::platform();
  std::vector<std::string> backends{"cpu"};
  if (platform == "darwin-arm64") backends.push_back("metal");
  for (const auto& backend : backends) {
    auto exe = ggen::detail::executable(dir / ggen::server_version, backend);
    fs::create_directories(exe.parent_path());
    if (ggen::detail::is_windows()) {
      fs::copy_file(binary(), exe, fs::copy_options::overwrite_existing);
    } else {
      fs::create_symlink(binary(), exe);
    }
  }
  return dir;
}

Fake::Fake() : bin_("bin"), models_("models"), out_("out") { link_binary_dir(bin_.path()); }

ggen::Options Fake::options() const {
  ggen::Options options;
  options.binary_dir = bin();
  options.model_dirs = {models()};
  options.backend = "cpu";
  options.engine = "fake";
  return options;
}

void contains(const ggen::json& actual, const ggen::json& expected, const std::string& path) {
  if (expected.is_object()) {
    if (expected.value("$type", "") == "integer") {
      if (!actual.is_number_integer()) throw t::Failure(path + ": " + actual.dump() + " is not an integer");
      return;
    }
    if (expected.value("$type", "") == "number") {
      if (!actual.is_number()) throw t::Failure(path + ": " + actual.dump() + " is not a number");
      return;
    }
    if (expected.contains("$suffix") && expected["$suffix"].is_array()) {
      const auto& suffix = expected["$suffix"];
      if (!actual.is_array() || actual.size() < suffix.size() ||
          !std::equal(suffix.begin(), suffix.end(), actual.end() - static_cast<std::ptrdiff_t>(suffix.size()))) {
        throw t::Failure(path + ": " + actual.dump() + " does not end with " + suffix.dump());
      }
      return;
    }
    if (!actual.is_object()) throw t::Failure(path + ": " + actual.dump() + " is not an object");
    for (const auto& [key, value] : expected.items()) {
      contains(actual.contains(key) ? actual[key] : ggen::json(nullptr), value, path + "." + key);
    }
    return;
  }
  if (actual != expected) throw t::Failure(path + ": " + actual.dump() + " != " + expected.dump());
}

namespace {

ggen::json metadata(const ggen::Output& o) {
  ggen::json m{{"type", o.type}, {"mediaType", o.media_type}};
  if (o.width) m["width"] = *o.width;
  if (o.height) m["height"] = *o.height;
  if (o.fps) m["fps"] = *o.fps;
  if (o.count) m["count"] = *o.count;
  if (o.sample_rate) m["sampleRate"] = *o.sample_rate;
  if (o.channels) m["channels"] = *o.channels;
  if (o.dtype) m["dtype"] = *o.dtype;
  if (o.byte_order) m["byteOrder"] = *o.byte_order;
  if (o.layout) m["layout"] = *o.layout;
  if (o.audio) m["audio"] = {{"sampleRate", o.audio->sample_rate}, {"channels", o.audio->channels}};
  return m;
}

void check_file(const ggen::Output& file) {
  auto bytes = file.bytes();
  CHECK_EQ(static_cast<std::int64_t>(bytes.size()), file.size);
  ggen::detail::Sha256 digest;
  digest.update(bytes.data(), bytes.size());
  CHECK_EQ(digest.hex(), file.sha256);
}

}  // namespace

std::vector<ggen::Output> files(const ggen::Output& output) {
  return output.type == "images" ? output.items : std::vector<ggen::Output>{output};
}

void check_outputs(const ggen::Result& result, const ggen::json& expected) {
  std::vector<std::string> names;
  for (const auto& [name, output] : result.outputs()) names.push_back(name);
  std::vector<std::string> expected_names;
  for (const auto& [name, m] : expected.items()) expected_names.push_back(name);
  CHECK(names == expected_names);
  for (const auto& [name, m] : expected.items()) {
    const auto& output = result.at(name);
    contains(metadata(output), m, name);
    for (const auto& file : files(output)) check_file(file);
  }
}

}  // namespace support
