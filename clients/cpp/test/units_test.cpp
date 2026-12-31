#include <fstream>
#include <future>
#include <regex>
#include <sstream>
#include <thread>

#include "binary.hpp"
#include "process.hpp"
#include "sha256.hpp"
#include "support.hpp"
#include "test.hpp"
#include "util.hpp"
#include "zip.hpp"

using ggen::json;
namespace detail = ggen::detail;

namespace {

std::string sha256(const std::string& data) {
  detail::Sha256 digest;
  digest.update(data);
  return digest.hex();
}

std::string inflate(const std::string& compressed) {
  std::istringstream in(compressed);
  std::ostringstream out;
  detail::inflate(in, compressed.size(), out);
  return out.str();
}

std::string le(std::uint64_t value, int bytes) {
  std::string out;
  for (int i = 0; i < bytes; ++i) out.push_back(static_cast<char>((value >> (8 * i)) & 0xff));
  return out;
}

// Raw DEFLATE of `data` in stored blocks of at most `block` bytes.
std::string stored(const std::string& data, std::size_t block) {
  std::string out;
  for (std::size_t at = 0; at == 0 || at < data.size(); at += block) {
    auto part = data.substr(at, block);
    bool last = at + block >= data.size();
    out.push_back(last ? 1 : 0);
    out += le(part.size(), 2) + le(part.size() ^ 0xffff, 2) + part;
  }
  return out;
}

// The text tests/fixtures/deflate.bin holds compressed.
std::string fixture_text() {
  static const char* words[] = {"teapot", "steam", "white",     "ceramic", "linen", "blue", "cloth", "light",
                                "spout",  "rises", "afternoon", "table",   "cup",   "tea",  "warm",  "pour"};
  std::string out;
  std::uint32_t x = 1;
  while (out.size() < 300000) {
    x = (x * 1103515245u + 12345u) & 0x7fffffff;
    out += words[(x >> 16) % 16];
    out += (x >> 8) % 7 == 0 ? '\n' : ' ';
  }
  return out.substr(0, 300000);
}

std::string zip_stored(const std::vector<std::pair<std::string, std::string>>& entries) {
  std::string locals;
  std::string central;
  for (const auto& [name, data] : entries) {
    auto offset = locals.size();
    locals += le(0x04034b50, 4) + le(20, 2) + le(0, 2) + le(0, 2) + le(0, 4) + le(0, 4) + le(data.size(), 4) +
              le(data.size(), 4) + le(name.size(), 2) + le(0, 2) + name + data;
    central += le(0x02014b50, 4) + le(0x0314, 2) + le(20, 2) + le(0, 2) + le(0, 2) + le(0, 4) + le(0, 4) +
               le(data.size(), 4) + le(data.size(), 4) + le(name.size(), 2) + le(0, 2) + le(0, 2) + le(0, 2) +
               le(0, 2) + le(0, 4) + le(offset, 4) + name;
  }
  return locals + central + le(0x06054b50, 4) + le(0, 2) + le(0, 2) + le(entries.size(), 2) + le(entries.size(), 2) +
         le(central.size(), 4) + le(locals.size(), 4) + le(0, 2);
}

}  // namespace

TEST("sha256 digests the standard vectors") {
  CHECK_EQ(sha256(""), std::string("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"));
  CHECK_EQ(sha256("abc"), std::string("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"));
  CHECK_EQ(sha256("abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
           std::string("248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"));
  detail::Sha256 split;
  std::string million(1000000, 'a');
  split.update(million.substr(0, 63));
  split.update(million.substr(63));
  CHECK_EQ(split.hex(), std::string("cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"));
}

TEST("a transcript without speech has no language, and only a transcript output reads as one") {
  auto silent = json::parse(R"({"text": "", "language": null, "spans": []})").get<ggen::Transcript>();
  CHECK(!silent.language);
  CHECK_EQ(json(silent), json::parse(R"({"text": "", "language": null, "spans": []})"));
  ggen::Output image;
  image.type = "image";
  CHECK_THROWS(std::logic_error, error, image.read_transcript());
  CHECK(std::string(error.what()).find("not a transcript") != std::string::npos);
}

TEST("only a beats output reads as beats") {
  auto beats = json::parse(R"({"beats": [0.5, 1.0], "downbeats": [0.5]})").get<ggen::Beats>();
  CHECK_EQ(json(beats), json::parse(R"({"beats": [0.5, 1.0], "downbeats": [0.5]})"));
  ggen::Output image;
  image.type = "image";
  CHECK_THROWS(std::logic_error, error, image.read_beats());
  CHECK(std::string(error.what()).find("not beats") != std::string::npos);
}

TEST("only an intrinsics output reads as intrinsics, and only an embedding output as an embedding") {
  auto intrinsics = json::parse(R"({"matrix": [[48, 0, 24], [0, 48, 16], [0, 0, 1]]})").get<ggen::Intrinsics>();
  CHECK_EQ(json(intrinsics), json::parse(R"({"matrix": [[48.0, 0.0, 24.0], [0.0, 48.0, 16.0], [0.0, 0.0, 1.0]]})"));
  auto embedding = json::parse(R"({"vector": [0.6, 0, 0.8]})").get<ggen::Embedding>();
  CHECK_EQ(json(embedding), json::parse(R"({"vector": [0.6, 0.0, 0.8]})"));
  ggen::Output image;
  image.type = "image";
  CHECK_THROWS(std::logic_error, intrinsics_error, image.read_intrinsics());
  CHECK(std::string(intrinsics_error.what()).find("not intrinsics") != std::string::npos);
  CHECK_THROWS(std::logic_error, embedding_error, image.read_embedding());
  CHECK(std::string(embedding_error.what()).find("not an embedding") != std::string::npos);
}

TEST("only a detections output reads as detections") {
  auto source =
      json::parse(R"({"detections": [{"box": {"x0": 1, "y0": 2, "x1": 3, "y1": 4}, "label": "cup", "score": 0.75}]})");
  CHECK_EQ(json(source.get<ggen::Detections>()), source);
  ggen::Output image;
  image.type = "image";
  CHECK_THROWS(std::logic_error, error, image.read_detections());
  CHECK(std::string(error.what()).find("not detections") != std::string::npos);
}

TEST("only a shots output reads as shots") {
  auto source = json::parse(R"({"fps": 29.97, "shots": [{"start": 0, "end": 2}, {"start": 3, "end": 4}]})");
  CHECK_EQ(json(source.get<ggen::Shots>()), source);
  ggen::Output image;
  image.type = "image";
  CHECK_THROWS(std::logic_error, error, image.read_shots());
  CHECK(std::string(error.what()).find("not shots") != std::string::npos);
}

TEST("only a tracks output reads as tracks") {
  auto source = json::parse(R"({"fps": 29.97, "tracks": [{"id": 1, "label": "cat", "boxes":
      [{"frame": 2, "score": 0.5, "box": {"x0": 1, "y0": 2, "x1": 3, "y1": 4}}]}]})");
  CHECK_EQ(json(source.get<ggen::Tracks>()), source);
  ggen::Output image;
  image.type = "image";
  CHECK_THROWS(std::logic_error, error, image.read_tracks());
  CHECK(std::string(error.what()).find("not tracks") != std::string::npos);
}

TEST("only a poses output reads as poses") {
  auto source = json::parse(R"({"poses": [{"keypoints": [{"x": 1.5, "y": 2.5, "score": 0.75}]}]})");
  CHECK_EQ(json(source.get<ggen::Poses>()), source);
  ggen::Output image;
  image.type = "image";
  CHECK_THROWS(std::logic_error, error, image.read_poses());
  CHECK(std::string(error.what()).find("not poses") != std::string::npos);
}

TEST("only a faces output reads as faces") {
  auto source = json::parse(
      R"({"faces": [{"box": {"x0": 4, "y0": 2, "x1": 20, "y1": 30}, "landmarks": [{"x": 8.5, "y": 10}, {"x": 15.5, "y": 10}, {"x": 12, "y": 16}, {"x": 9, "y": 22}, {"x": 15, "y": 22}], "score": 0.75}]})");
  CHECK_EQ(json(source.get<ggen::Faces>()), source);
  ggen::Output image;
  image.type = "image";
  CHECK_THROWS(std::logic_error, error, image.read_faces());
  CHECK(std::string(error.what()).find("not faces") != std::string::npos);
}

TEST("only a caption output reads as caption") {
  auto source = json::parse(R"({"text": "a cup and a spoon"})");
  CHECK_EQ(json(source.get<ggen::Caption>()), source);
  ggen::Output image;
  image.type = "image";
  CHECK_THROWS(std::logic_error, error, image.read_caption());
  CHECK(std::string(error.what()).find("not caption") != std::string::npos);
}

TEST("only a classes output reads as classes") {
  auto source = json::parse(R"({"classes": [{"label": "stirring", "score": 0.75}]})");
  CHECK_EQ(json(source.get<ggen::Classes>()), source);
  ggen::Output image;
  image.type = "image";
  CHECK_THROWS(std::logic_error, error, image.read_classes());
  CHECK(std::string(error.what()).find("not classes") != std::string::npos);
}

TEST("only a trajectories output reads as trajectories") {
  auto source =
      json::parse(R"({"fps": 24.0, "trajectories": [{"positions": [{"x": 4.5, "y": 8.5, "visible": true}]}]})");
  CHECK_EQ(json(source.get<ggen::Trajectories>()), source);
  ggen::Output image;
  image.type = "image";
  CHECK_THROWS(std::logic_error, error, image.read_trajectories());
  CHECK(std::string(error.what()).find("not trajectories") != std::string::npos);
}

TEST("only a cameras output reads as cameras") {
  auto source = json::parse(
      R"({"fps": 24.0, "cameras": [{"intrinsics": [[48.5, 0.0, 24.0], [0.0, 48.5, 16.0], [0.0, 0.0, 1.0]], "extrinsics": [[1.0, 0.0, 0.0, 0.5], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]}]})");
  CHECK_EQ(json(source.get<ggen::Cameras>()), source);
  ggen::Output image;
  image.type = "image";
  CHECK_THROWS(std::logic_error, error, image.read_cameras());
  CHECK(std::string(error.what()).find("not cameras") != std::string::npos);
}

TEST("inflate decodes stored, fixed and dynamic blocks") {
  std::string text(70000, '\0');
  for (std::size_t i = 0; i < text.size(); ++i) text[i] = static_cast<char>(i * 7 % 251);
  CHECK(inflate(stored(text, 30000)) == text);
  CHECK(inflate(stored("", 10)).empty());
  CHECK_EQ(inflate(std::string("\x03\x00", 2)), std::string());
  auto compressed = support::read_file(support::root() / "clients" / "cpp" / "test" / "fixtures" / "deflate.bin");
  CHECK(inflate(compressed) == fixture_text());
}

TEST("inflate refuses truncated and invalid data") {
  auto compressed = support::read_file(support::root() / "clients" / "cpp" / "test" / "fixtures" / "deflate.bin");
  bool truncated = false;
  try {
    inflate(compressed.substr(0, compressed.size() / 2));
  } catch (const std::runtime_error&) {
    truncated = true;
  }
  CHECK(truncated);
  bool invalid = false;
  try {
    inflate(std::string("\x07", 1));
  } catch (const std::runtime_error&) {
    invalid = true;
  }
  CHECK(invalid);
}

TEST("extract places files and directories and refuses entries outside the destination") {
  support::TempDir dir("zip");
  support::write_file(dir / "ok.zip", zip_stored({{"bin/", ""}, {"bin/a.txt", "a"}, {"lib/b.txt", "bb"}}));
  detail::extract(dir / "ok.zip", dir / "out");
  CHECK_EQ(support::read_file(dir / "out" / "bin" / "a.txt"), std::string("a"));
  CHECK_EQ(support::read_file(dir / "out" / "lib" / "b.txt"), std::string("bb"));
  for (const std::string name : {"../evil", "/abs", "a\\b", "c:/x"}) {
    support::write_file(dir / "bad.zip", zip_stored({{name, "x"}}));
    std::string message;
    try {
      detail::extract(dir / "bad.zip", dir / "bad");
    } catch (const std::runtime_error& e) {
      message = e.what();
    }
    CHECK(message.find("unsafe entry") != std::string::npos);
  }
  support::write_file(dir / "not.zip", "not a zip archive at all, just text");
  std::string message;
  try {
    detail::extract(dir / "not.zip", dir / "not");
  } catch (const std::runtime_error& e) {
    message = e.what();
  }
  CHECK(message.find("not a zip archive") != std::string::npos);
}

TEST("a child receives its arguments, environment and stdin as given") {
  std::vector<std::string> args{"plain", "with space", "quote\"d", "back\\slash\\", "tail\\\\\"", "", "日本語"};
  auto child = detail::Child::spawn(ECHO_ARGS, args, {{"GGEN_TEST_ENV", "値 value"}}, true);
  std::string err;
  std::thread errors([&] {
    char buffer[256];
    while (auto n = child->read_stderr(buffer, sizeof buffer)) err.append(buffer, n);
  });
  CHECK(child->write_stdin("piped"));
  child->close_stdin();
  std::string out;
  char buffer[256];
  while (auto n = child->read_stdout(buffer, sizeof buffer)) out.append(buffer, n);
  errors.join();
  CHECK(child->wait().success());
  auto echoed = json::parse(out);
  CHECK(echoed["args"].get<std::vector<std::string>>() == args);
  CHECK_EQ(echoed["env"].get<std::string>(), std::string("値 value"));
  CHECK_EQ(err, std::string("piped"));
}

TEST("a write to the stdin of an ended child fails while other threads run") {
  auto child = detail::Child::spawn(ECHO_ARGS, {}, {}, true);
  child->kill();
  CHECK(!child->wait().success());
  std::promise<void> done;
  std::thread other([ended = done.get_future()] { ended.wait(); });
  bool written = child->write_stdin("late");
  done.set_value();
  other.join();
  CHECK(!written);
}

TEST("capture reports the exit status, and a missing program fails to spawn") {
  auto captured = detail::capture(ECHO_ARGS, {"fail"});
  CHECK_EQ(captured.status.code, 3);
  CHECK(!captured.status.success());
  bool failed = false;
  try {
    detail::capture(support::root() / "no-such-program", {});
  } catch (const std::system_error&) {
    failed = true;
  }
  CHECK(failed);
}

TEST("the package runs the server of this tree and shares its major and minor") {
  auto cargo = support::read_file(support::root() / "Cargo.toml");
  std::smatch match;
  CHECK(std::regex_search(cargo, match, std::regex("\\[package\\][^\\[]*?\\nversion = \"([^\"]+)\"")));
  CHECK_EQ(match[1].str(), std::string(ggen::server_version));
  auto parts = [](const std::string& v) {
    std::vector<int> out;
    std::stringstream s(v);
    for (std::string p; std::getline(s, p, '.');) out.push_back(std::stoi(p));
    return out;
  };
  auto client = parts(ggen::version);
  auto server = parts(ggen::server_version);
  CHECK(client[0] == server[0] && client[1] == server[1]);
  CHECK(client[2] >= server[2]);
}

// Downloads the CPU binary of the server version into $GGEN_RESOLVE_DIR and appends
// GGEN_BIN=<its path> to $GGEN_RESOLVE_ENV, for testing a release against it.
TEST("resolve the released binary", "release") {
  auto dir = detail::env("GGEN_RESOLVE_DIR");
  if (!dir) SKIP("GGEN_RESOLVE_DIR is unset");
  detail::ResolveOptions options;
  options.binary_dir = detail::from_utf8(*dir);
  auto resolved = detail::resolve(options, "cpu");
  if (auto file = detail::env("GGEN_RESOLVE_ENV")) {
    std::ofstream(detail::from_utf8(*file), std::ios::app) << "GGEN_BIN=" << detail::to_utf8(resolved.path) << "\n";
  }
}
