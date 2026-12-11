#include "support.hpp"

#include <fstream>
#include <sstream>

#include "binary.hpp"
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

Server::Server(const std::vector<std::string>& args, const ggen::detail::Env& env) {
  std::vector<std::string> arguments{"serve", "--exit-on-stdin-eof"};
  arguments.insert(arguments.end(), args.begin(), args.end());
  child_ = ggen::detail::Child::spawn(binary(), arguments, env, true);
  errors_ = std::thread([this] {
    char buffer[4096];
    while (child_->read_stderr(buffer, sizeof buffer) > 0) {
    }
  });
  std::string line;
  char c = 0;
  while (child_->read_stdout(&c, 1) == 1 && c != '\n') line += c;
  port_ = ggen::json::parse(line).at("port").get<int>();
  output_ = std::thread([this] {
    char buffer[4096];
    while (child_->read_stdout(buffer, sizeof buffer) > 0) {
    }
  });
}

Server::~Server() {
  child_->close_stdin();
  output_.join();
  errors_.join();
  child_->wait();
}

}  // namespace support
