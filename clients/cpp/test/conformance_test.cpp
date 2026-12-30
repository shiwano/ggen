#include <exception>
#include <filesystem>
#include <functional>
#include <limits>
#include <map>
#include <memory>
#include <mutex>
#include <optional>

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
    if (value.contains("$notFinite")) return std::numeric_limits<double>::quiet_NaN();
    json resolved = json::object();
    for (const auto& [key, v] : value.items()) resolved[key] = resolve_media(v);
    return resolved;
  }
  return value;
}

json progress_json(const ggen::Progress& p) {
  json j{{"status", p.status}};
  if (p.queue_position) j["queuePosition"] = *p.queue_position;
  j["fraction"] = p.fraction ? json(*p.fraction) : json(nullptr);
  return j;
}

json read_contents(const ggen::Output& output) {
  static const std::map<std::string, std::function<json(const ggen::Output&)>> readers{
      {"transcript", [](const ggen::Output& o) { return json(o.read_transcript()); }},
      {"beats", [](const ggen::Output& o) { return json(o.read_beats()); }},
      {"intrinsics", [](const ggen::Output& o) { return json(o.read_intrinsics()); }},
      {"embedding", [](const ggen::Output& o) { return json(o.read_embedding()); }},
      {"detections", [](const ggen::Output& o) { return json(o.read_detections()); }},
      {"shots", [](const ggen::Output& o) { return json(o.read_shots()); }},
      {"tracks", [](const ggen::Output& o) { return json(o.read_tracks()); }},
      {"poses", [](const ggen::Output& o) { return json(o.read_poses()); }},
      {"faces", [](const ggen::Output& o) { return json(o.read_faces()); }},
      {"caption", [](const ggen::Output& o) { return json(o.read_caption()); }},
      {"classes", [](const ggen::Output& o) { return json(o.read_classes()); }},
      {"trajectories", [](const ggen::Output& o) { return json(o.read_trajectories()); }},
      {"cameras", [](const ggen::Output& o) { return json(o.read_cameras()); }},
  };
  return readers.at(output.type)(output);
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
  std::string id;
  if (c.contains("id")) id = c["id"].is_object() ? "\xff" : c["id"].get<std::string>();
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
                                                  .formats = c.value("formats", json(nullptr)),
                                                  .id = id,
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
    support::check_outputs(result, expect["outputs"]);
  }
  if (expect.contains("contents")) {
    for (const auto& [name, contents] : expect["contents"].items()) {
      support::contains(read_contents(result.at(name)), contents, name);
    }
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
