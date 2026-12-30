#pragma once

#include <filesystem>
#include <string>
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

// Throws `t::Failure` unless `actual` matches `expected` as conformance cases define it.
void contains(const ggen::json& actual, const ggen::json& expected, const std::string& path);

// The type, media type and metadata of `output`, with the keys of its event.
ggen::json metadata(const ggen::Output& output);

// The contents of `output`, read as its type and written back.
ggen::json read_contents(const ggen::Output& output);

// The outputs that hold a file: the items of `images`, else the output.
std::vector<ggen::Output> files(const ggen::Output& output);

// Throws `t::Failure` unless `result` holds exactly the outputs `expected` and each file is whole.
void check_outputs(const ggen::Result& result, const ggen::json& expected);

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
