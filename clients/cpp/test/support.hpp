#pragma once

#include <filesystem>
#include <memory>
#include <string>
#include <thread>
#include <vector>

#include "ggen/ggen.hpp"
#include "process.hpp"

namespace support {

namespace fs = std::filesystem;

fs::path root();
fs::path binary();
fs::path media(const std::string& name);
std::string read_file(const fs::path& path);
void write_file(const fs::path& path, const std::string& text);
void write_script(const fs::path& path, const std::string& text);

// A directory removed with the object.
class TempDir {
 public:
  explicit TempDir(const std::string& prefix);
  ~TempDir();
  TempDir(const TempDir&) = delete;
  TempDir& operator=(const TempDir&) = delete;
  const fs::path& path() const { return path_; }
  fs::path operator/(const std::string& name) const { return path_ / name; }

 private:
  fs::path path_;
};

// A `binary_dir` whose cpu backend, and metal on Apple Silicon, link to the binary under test.
fs::path link_binary_dir(const fs::path& dir);

// The options of a session of the binary under test with the fake engine, and its directories.
class Fake {
 public:
  Fake();
  ggen::Options options() const;
  const fs::path& bin() const { return bin_.path(); }
  const fs::path& models() const { return models_.path(); }
  const fs::path& out() const { return out_.path(); }

 private:
  TempDir bin_;
  TempDir models_;
  TempDir out_;
};

// `ggen serve --exit-on-stdin-eof`, ended with the object.
class Server {
 public:
  Server(const std::vector<std::string>& args, const ggen::detail::Env& env);
  ~Server();
  int port() const { return port_; }

 private:
  std::unique_ptr<ggen::detail::Child> child_;
  std::thread errors_;
  std::thread output_;
  int port_ = 0;
};

// Throws `t::Failure` unless `actual` matches `expected` as conformance cases define it.
void contains(const ggen::json& actual, const ggen::json& expected, const std::string& path);

// The ggen error `statement` throws.
template <typename F>
ggen::GGenError error_of(F&& statement) {
  try {
    statement();
  } catch (const ggen::GGenError& e) {
    return e;
  }
  throw std::runtime_error("no GGenError was thrown");
}

}  // namespace support
