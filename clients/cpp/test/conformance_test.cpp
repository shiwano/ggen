#include <exception>
#include <filesystem>
#include <memory>
#include <mutex>
#include <optional>

#include "sha256.hpp"
#include "support.hpp"
#include "test.hpp"

using ggen::json;
namespace fs = std::filesystem;

namespace {

fs::path dir() { return support::root() / "tests" / "conformance"; }

// One session for all cases.
ggen::GGen& session() {
  static support::Fake fake;
  static ggen::GGen g = ggen::GGen::open(fake.options());
  return g;
}

json resolve_media(const json& value) {
  if (value.is_array()) {
    json resolved = json::array();
    for (const auto& v : value) resolved.push_back(resolve_media(v));
    return resolved;
  }
  if (value.is_object()) {
    if (value.contains("$media") && value["$media"].is_string()) {
      return ggen::detail::to_utf8(dir() / "media" / value["$media"].get<std::string>());
    }
    if (value.contains("$relative") && value["$relative"].is_string()) return value["$relative"];
    if (value.contains("$nested") && value["$nested"].is_number_integer()) {
      json nested = json::array();
      for (int i = 1; i < value["$nested"].get<int>(); ++i) nested = json::array({nested});
      return nested;
    }
    json resolved = json::object();
    for (const auto& [key, v] : value.items()) resolved[key] = resolve_media(v);
    return resolved;
  }
  return value;
}

json metadata(const ggen::Output& o) {
  json m{{"type", o.type}, {"mediaType", o.media_type}};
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

json progress_json(const ggen::Progress& p) {
  json j{{"status", p.status}};
  if (p.queue_position) j["queuePosition"] = *p.queue_position;
  j["fraction"] = p.fraction ? json(*p.fraction) : json(nullptr);
  return j;
}

void check_file(const ggen::Output& file) {
  auto bytes = file.bytes();
  CHECK_EQ(static_cast<std::int64_t>(bytes.size()), file.size);
  ggen::detail::Sha256 digest;
  digest.update(bytes.data(), bytes.size());
  CHECK_EQ(digest.hex(), file.sha256);
}

struct CurrentPath {
  fs::path saved = fs::current_path();
  ~CurrentPath() { fs::current_path(saved); }
};

void run_case(const json& c) {
  auto& g = session();
  std::optional<CurrentPath> cwd;
  if (c.contains("cwd")) {
    cwd.emplace();
    fs::current_path(dir() / c["cwd"].get<std::string>());
  }
  std::mutex lock;
  std::vector<ggen::Progress> progress;
  std::vector<ggen::LogRecord> logged;
  std::shared_ptr<ggen::Job> job;
  bool cancel = c.value("cancel", "") == "onProgress";
  auto on_progress = [&](const ggen::Progress& p) {
    std::lock_guard guard(lock);
    progress.push_back(p);
    if (cancel && p.fraction && job) job->cancel();
  };
  auto on_log = [&](const ggen::LogRecord& record) {
    std::lock_guard guard(lock);
    logged.push_back(record);
  };
  std::exception_ptr submit_error;
  try {
    std::lock_guard guard(lock);
    if (c.contains("fetch")) {
      job = std::make_shared<ggen::Job>(
          g.submit_fetch(c["fetch"].get<std::string>(), {.components = c.value("components", json(nullptr)),
                                                         .on_progress = on_progress,
                                                         .on_log = on_log,
                                                         .verify = c.value("verify", false)}));
    } else {
      job = std::make_shared<ggen::Job>(
          g.submit(c["kind"].get<std::string>(), {.inputs = resolve_media(c["inputs"]),
                                                  .params = c.value("params", json::object()),
                                                  .formats = c.value("formats", json(nullptr)),
                                                  .id = c.value("id", std::string()),
                                                  .on_progress = on_progress,
                                                  .on_log = on_log}));
    }
  } catch (const ggen::GGenError&) {
    submit_error = std::current_exception();
  }
  const auto& expect = c["expect"];
  if (expect.contains("error") || expect.contains("cancelled")) {
    auto error = support::error_of([&] {
      if (submit_error) std::rethrow_exception(submit_error);
      job->result();
    });
    json expected = expect.contains("cancelled") ? json{{"code", "CANCELLED"}} : expect["error"];
    CHECK_EQ(error.code(), expected["code"].get<std::string>());
    if (expected.contains("field")) CHECK_EQ(error.field().value_or(""), expected["field"].get<std::string>());
    if (expected.contains("message")) CHECK_EQ(std::string(error.what()), expected["message"].get<std::string>());
    if (expected.value("log", false)) {
      CHECK(!error.log().empty());
      std::lock_guard guard(lock);
      CHECK(error.log() == logged);
    }
    return;
  }
  if (submit_error) std::rethrow_exception(submit_error);
  auto result = job->result();
  if (c.contains("fetch")) return;
  if (expect.contains("outputs")) {
    std::vector<std::string> names;
    for (const auto& [name, output] : result.outputs()) names.push_back(name);
    std::vector<std::string> expected_names;
    for (const auto& [name, m] : expect["outputs"].items()) expected_names.push_back(name);
    CHECK(names == expected_names);
    for (const auto& [name, m] : expect["outputs"].items()) {
      const auto& output = result.at(name);
      support::contains(metadata(output), m, name);
      if (output.type == "images") {
        for (const auto& item : output.items) check_file(item);
      } else {
        check_file(output);
      }
    }
  }
  if (expect.contains("transcript")) {
    const auto& output = result.at("transcript");
    CHECK_EQ(output.type, std::string("transcript"));
    support::contains(json(output.read_transcript()), expect["transcript"], "transcript");
  }
  if (expect.contains("beats")) {
    const auto& output = result.at("beats");
    CHECK_EQ(output.type, std::string("beats"));
    support::contains(json(output.read_beats()), expect["beats"], "beats");
  }
  if (expect.contains("intrinsics")) {
    const auto& output = result.at("intrinsics");
    CHECK_EQ(output.type, std::string("intrinsics"));
    support::contains(json(output.read_intrinsics()), expect["intrinsics"], "intrinsics");
  }
  if (expect.contains("embedding")) {
    const auto& output = result.at("embedding");
    CHECK_EQ(output.type, std::string("embedding"));
    support::contains(json(output.read_embedding()), expect["embedding"], "embedding");
  }
  if (expect.contains("detections")) {
    const auto& output = result.at("detections");
    CHECK_EQ(output.type, std::string("detections"));
    support::contains(json(output.read_detections()), expect["detections"], "detections");
  }
  if (expect.contains("shots")) {
    const auto& output = result.at("shots");
    CHECK_EQ(output.type, std::string("shots"));
    support::contains(json(output.read_shots()), expect["shots"], "shots");
  }
  if (expect.contains("tracks")) {
    const auto& output = result.at("tracks");
    CHECK_EQ(output.type, std::string("tracks"));
    support::contains(json(output.read_tracks()), expect["tracks"], "tracks");
  }
  if (expect.contains("poses")) {
    const auto& output = result.at("poses");
    CHECK_EQ(output.type, std::string("poses"));
    support::contains(json(output.read_poses()), expect["poses"], "poses");
  }
  if (expect.contains("faces")) {
    const auto& output = result.at("faces");
    CHECK_EQ(output.type, std::string("faces"));
    support::contains(json(output.read_faces()), expect["faces"], "faces");
  }
  if (expect.contains("caption")) {
    const auto& output = result.at("caption");
    CHECK_EQ(output.type, std::string("caption"));
    support::contains(json(output.read_caption()), expect["caption"], "caption");
  }
  if (expect.contains("classes")) {
    const auto& output = result.at("classes");
    CHECK_EQ(output.type, std::string("classes"));
    support::contains(json(output.read_classes()), expect["classes"], "classes");
  }
  if (expect.contains("trajectories")) {
    const auto& output = result.at("trajectories");
    CHECK_EQ(output.type, std::string("trajectories"));
    support::contains(json(output.read_trajectories()), expect["trajectories"], "trajectories");
  }
  if (expect.contains("cameras")) {
    const auto& output = result.at("cameras");
    CHECK_EQ(output.type, std::string("cameras"));
    support::contains(json(output.read_cameras()), expect["cameras"], "cameras");
  }
  if (expect.contains("request")) support::contains(result.request(), expect["request"], "request");
  if (expect.contains("progress")) {
    std::lock_guard guard(lock);
    bool matched = false;
    for (const auto& p : progress) {
      try {
        support::contains(progress_json(p), expect["progress"], "progress");
        matched = true;
      } catch (const t::Failure&) {
      }
    }
    if (!matched) throw t::Failure("no progress matches " + expect["progress"].dump());
  }
}

}  // namespace

void register_conformance_cases() {
  auto cases = json::parse(support::read_file(dir() / "cases.json"));
  for (const auto& c : cases["cases"]) {
    t::cases().push_back({"conformance: " + c["name"].get<std::string>(), {"server"}, [c] { run_case(c); }});
  }
}
