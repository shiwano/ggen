#include "ggen/ggen.hpp"

#include <algorithm>
#include <iterator>
#include <tuple>

#include "binary.hpp"
#include "http.hpp"
#include "server.hpp"
#include "session.hpp"
#include "util.hpp"

namespace fs = std::filesystem;

namespace ggen {

GGenError::GGenError(std::string code, const std::string& message, std::optional<std::string> field,
                     std::vector<LogRecord> log, std::string process_stderr)
    : std::runtime_error(message),
      code_(std::move(code)),
      field_(std::move(field)),
      log_(std::move(log)),
      stderr_(std::move(process_stderr)) {}

fs::path Output::file() const {
  if (!moves_ || origin_.empty()) throw std::logic_error(name + " has no file; read the files of its items");
  return moves_->path_of(origin_, name);
}

std::vector<std::uint8_t> Output::bytes() const {
  auto path = file();
  std::ifstream in(path, std::ios::binary);
  if (!in) {
    throw fs::filesystem_error("cannot open", path, std::make_error_code(std::errc::no_such_file_or_directory));
  }
  return std::vector<std::uint8_t>(std::istreambuf_iterator<char>(in), std::istreambuf_iterator<char>());
}

std::ifstream Output::open() const {
  auto path = file();
  std::ifstream in(path, std::ios::binary);
  if (!in) {
    throw fs::filesystem_error("cannot open", path, std::make_error_code(std::errc::no_such_file_or_directory));
  }
  return in;
}

fs::path Output::save(const fs::path& path) const {
  if (!moves_ || origin_.empty()) throw std::logic_error(name + " has no file; save the files of its items");
  return moves_->save(origin_, name, path);
}

Transcript Output::read_transcript() const {
  if (type != "transcript") throw std::logic_error(name + " is not a transcript");
  auto in = open();
  return json::parse(in).get<Transcript>();
}

Beats Output::read_beats() const {
  if (type != "beats") throw std::logic_error(name + " is not beats");
  auto in = open();
  return json::parse(in).get<Beats>();
}

Intrinsics Output::read_intrinsics() const {
  if (type != "intrinsics") throw std::logic_error(name + " is not intrinsics");
  auto in = open();
  return json::parse(in).get<Intrinsics>();
}

Embedding Output::read_embedding() const {
  if (type != "embedding") throw std::logic_error(name + " is not an embedding");
  auto in = open();
  return json::parse(in).get<Embedding>();
}

Detections Output::read_detections() const {
  if (type != "detections") throw std::logic_error(name + " is not detections");
  auto in = open();
  return json::parse(in).get<Detections>();
}

Shots Output::read_shots() const {
  if (type != "shots") throw std::logic_error(name + " is not shots");
  auto in = open();
  return json::parse(in).get<Shots>();
}

Tracks Output::read_tracks() const {
  if (type != "tracks") throw std::logic_error(name + " is not tracks");
  auto in = open();
  return json::parse(in).get<Tracks>();
}

Poses Output::read_poses() const {
  if (type != "poses") throw std::logic_error(name + " is not poses");
  auto in = open();
  return json::parse(in).get<Poses>();
}

Faces Output::read_faces() const {
  if (type != "faces") throw std::logic_error(name + " is not faces");
  auto in = open();
  return json::parse(in).get<Faces>();
}

Caption Output::read_caption() const {
  if (type != "caption") throw std::logic_error(name + " is not caption");
  auto in = open();
  return json::parse(in).get<Caption>();
}

Classes Output::read_classes() const {
  if (type != "classes") throw std::logic_error(name + " is not classes");
  auto in = open();
  return json::parse(in).get<Classes>();
}

Trajectories Output::read_trajectories() const {
  if (type != "trajectories") throw std::logic_error(name + " is not trajectories");
  auto in = open();
  return json::parse(in).get<Trajectories>();
}

Cameras Output::read_cameras() const {
  if (type != "cameras") throw std::logic_error(name + " is not cameras");
  auto in = open();
  return json::parse(in).get<Cameras>();
}

void to_json(json& j, const TranscriptSpan& span) {
  j = json{{"text", span.text}, {"start", span.start}, {"end", span.end}, {"speaker", nullptr}};
  if (span.speaker) j["speaker"] = *span.speaker;
}

void from_json(const json& j, TranscriptSpan& span) {
  span.text = j.at("text").get<std::string>();
  span.start = j.at("start").get<double>();
  span.end = j.at("end").get<double>();
  const auto& speaker = j.at("speaker");
  span.speaker = speaker.is_null() ? std::nullopt : std::optional(speaker.get<std::string>());
}

void to_json(json& j, const Transcript& transcript) {
  j = json{{"text", transcript.text},
           {"language", transcript.language ? json(*transcript.language) : json(nullptr)},
           {"spans", transcript.spans}};
}

void from_json(const json& j, Transcript& transcript) {
  transcript.text = j.at("text").get<std::string>();
  const auto& language = j.at("language");
  transcript.language = language.is_null() ? std::nullopt : std::optional(language.get<std::string>());
  transcript.spans = j.at("spans").get<std::vector<TranscriptSpan>>();
}

void to_json(json& j, const Beats& beats) { j = json{{"beats", beats.beats}, {"downbeats", beats.downbeats}}; }

void from_json(const json& j, Beats& beats) {
  beats.beats = j.at("beats").get<std::vector<double>>();
  beats.downbeats = j.at("downbeats").get<std::vector<double>>();
}

void to_json(json& j, const Intrinsics& intrinsics) { j = json{{"matrix", intrinsics.matrix}}; }

void from_json(const json& j, Intrinsics& intrinsics) {
  intrinsics.matrix = j.at("matrix").get<std::array<std::array<double, 3>, 3>>();
}

void to_json(json& j, const Embedding& embedding) { j = json{{"vector", embedding.vector}}; }

void from_json(const json& j, Embedding& embedding) { embedding.vector = j.at("vector").get<std::vector<double>>(); }

void to_json(json& j, const Box& box) { j = json{{"x0", box.x0}, {"y0", box.y0}, {"x1", box.x1}, {"y1", box.y1}}; }

void from_json(const json& j, Box& box) {
  box.x0 = j.at("x0").get<int>();
  box.y0 = j.at("y0").get<int>();
  box.x1 = j.at("x1").get<int>();
  box.y1 = j.at("y1").get<int>();
}

void to_json(json& j, const Detection& detection) {
  j = json{{"box", detection.box}, {"label", detection.label}, {"score", detection.score}};
}

void from_json(const json& j, Detection& detection) {
  detection.box = j.at("box").get<Box>();
  detection.label = j.at("label").get<std::string>();
  detection.score = j.at("score").get<double>();
}

void to_json(json& j, const Detections& detections) { j = json{{"detections", detections.detections}}; }

void from_json(const json& j, Detections& detections) {
  detections.detections = j.at("detections").get<std::vector<Detection>>();
}

void to_json(json& j, const Shot& shot) { j = json{{"start", shot.start}, {"end", shot.end}}; }

void from_json(const json& j, Shot& shot) {
  shot.start = j.at("start").get<int>();
  shot.end = j.at("end").get<int>();
}

void to_json(json& j, const Shots& shots) { j = json{{"fps", shots.fps}, {"shots", shots.shots}}; }

void from_json(const json& j, Shots& shots) {
  shots.fps = j.at("fps").get<double>();
  shots.shots = j.at("shots").get<std::vector<Shot>>();
}

void to_json(json& j, const TrackedBox& box) { j = json{{"frame", box.frame}, {"score", box.score}, {"box", box.box}}; }

void from_json(const json& j, TrackedBox& box) {
  box.frame = j.at("frame").get<int>();
  box.score = j.at("score").get<double>();
  box.box = j.at("box").get<Box>();
}

void to_json(json& j, const ObjectTrack& track) {
  j = json{{"id", track.id}, {"label", track.label}, {"boxes", track.boxes}};
}

void from_json(const json& j, ObjectTrack& track) {
  track.id = j.at("id").get<int>();
  track.label = j.at("label").get<std::string>();
  track.boxes = j.at("boxes").get<std::vector<TrackedBox>>();
}

void to_json(json& j, const Tracks& tracks) { j = json{{"fps", tracks.fps}, {"tracks", tracks.tracks}}; }

void from_json(const json& j, Tracks& tracks) {
  tracks.fps = j.at("fps").get<double>();
  tracks.tracks = j.at("tracks").get<std::vector<ObjectTrack>>();
}

void to_json(json& j, const Keypoint& keypoint) {
  j = json{{"x", keypoint.x}, {"y", keypoint.y}, {"score", keypoint.score}};
}

void from_json(const json& j, Keypoint& keypoint) {
  keypoint.x = j.at("x").get<double>();
  keypoint.y = j.at("y").get<double>();
  keypoint.score = j.at("score").get<double>();
}

void to_json(json& j, const Pose& pose) { j = json{{"keypoints", pose.keypoints}}; }

void from_json(const json& j, Pose& pose) { pose.keypoints = j.at("keypoints").get<std::vector<Keypoint>>(); }

void to_json(json& j, const Poses& poses) { j = json{{"poses", poses.poses}}; }

void from_json(const json& j, Poses& poses) { poses.poses = j.at("poses").get<std::vector<Pose>>(); }

void to_json(json& j, const Landmark& landmark) { j = json{{"x", landmark.x}, {"y", landmark.y}}; }

void from_json(const json& j, Landmark& landmark) {
  landmark.x = j.at("x").get<double>();
  landmark.y = j.at("y").get<double>();
}

void to_json(json& j, const Face& face) {
  j = json{{"box", face.box}, {"landmarks", face.landmarks}, {"score", face.score}};
}

void from_json(const json& j, Face& face) {
  face.box = j.at("box").get<Box>();
  face.landmarks = j.at("landmarks").get<std::vector<Landmark>>();
  face.score = j.at("score").get<double>();
}

void to_json(json& j, const Faces& faces) { j = json{{"faces", faces.faces}}; }

void from_json(const json& j, Faces& faces) { faces.faces = j.at("faces").get<std::vector<Face>>(); }

void to_json(json& j, const Caption& caption) { j = json{{"text", caption.text}}; }

void from_json(const json& j, Caption& caption) { caption.text = j.at("text").get<std::string>(); }

void to_json(json& j, const ClassScore& score) { j = json{{"label", score.label}, {"score", score.score}}; }

void from_json(const json& j, ClassScore& score) {
  score.label = j.at("label").get<std::string>();
  score.score = j.at("score").get<double>();
}

void to_json(json& j, const Classes& classes) { j = json{{"classes", classes.classes}}; }

void from_json(const json& j, Classes& classes) { classes.classes = j.at("classes").get<std::vector<ClassScore>>(); }

void to_json(json& j, const TrackedPoint& point) {
  j = json{{"x", point.x}, {"y", point.y}, {"visible", point.visible}};
}

void from_json(const json& j, TrackedPoint& point) {
  point.x = j.at("x").get<double>();
  point.y = j.at("y").get<double>();
  point.visible = j.at("visible").get<bool>();
}

void to_json(json& j, const Trajectory& trajectory) { j = json{{"positions", trajectory.positions}}; }

void from_json(const json& j, Trajectory& trajectory) {
  trajectory.positions = j.at("positions").get<std::vector<TrackedPoint>>();
}

void to_json(json& j, const Trajectories& trajectories) {
  j = json{{"fps", trajectories.fps}, {"trajectories", trajectories.trajectories}};
}

void from_json(const json& j, Trajectories& trajectories) {
  trajectories.fps = j.at("fps").get<double>();
  trajectories.trajectories = j.at("trajectories").get<std::vector<Trajectory>>();
}

void to_json(json& j, const Camera& camera) {
  j = json{{"intrinsics", camera.intrinsics}, {"extrinsics", camera.extrinsics}};
}

void from_json(const json& j, Camera& camera) {
  camera.intrinsics = j.at("intrinsics").get<std::array<std::array<double, 3>, 3>>();
  camera.extrinsics = j.at("extrinsics").get<std::array<std::array<double, 4>, 3>>();
}

void to_json(json& j, const Cameras& cameras) { j = json{{"fps", cameras.fps}, {"cameras", cameras.cameras}}; }

void from_json(const json& j, Cameras& cameras) {
  cameras.fps = j.at("fps").get<double>();
  cameras.cameras = j.at("cameras").get<std::vector<Camera>>();
}

Result::Result(std::map<std::string, Output, std::less<>> outputs, json request)
    : outputs_(std::move(outputs)), request_(std::move(request)) {}

const Output& Result::at(std::string_view name) const {
  if (auto* output = find(name)) return *output;
  throw std::out_of_range("the result has no output " + std::string(name));
}

const Output* Result::find(std::string_view name) const {
  auto found = outputs_.find(name);
  return found == outputs_.end() ? nullptr : &found->second;
}

const std::string& Job::id() const { return state_->id; }

Result Job::result() const {
  if (auto session = state_->session.lock()) session->check_waiting();
  std::unique_lock guard(state_->lock);
  state_->settled.wait(guard, [&] { return state_->done; });
  if (state_->error) std::rethrow_exception(state_->error);
  return *state_->value;
}

bool Job::done() const {
  std::lock_guard guard(state_->lock);
  return state_->done;
}

void Job::cancel() const {
  if (done()) return;
  if (auto session = state_->session.lock()) session->cancel(state_);
}

namespace {

json absolute_path(const json& value) {
  if (value.get_ref<const std::string&>().empty()) return value;
  std::error_code error;
  auto path = fs::absolute(detail::from_utf8(value.get<std::string>()), error);
  return error ? value : json(detail::to_utf8(path.lexically_normal()));
}

json media_ref(const json& value) {
  if (value.is_string()) return json{{"path", absolute_path(value)}};
  if (value.is_array()) {
    json refs = json::array();
    for (const auto& v : value) refs.push_back(media_ref(v));
    return refs;
  }
  if (value.is_object()) {
    json ref = value;
    if (value.contains("path") && value["path"].is_string()) ref["path"] = absolute_path(value["path"]);
    if (value.contains("frames")) ref["frames"] = media_ref(value["frames"]);
    if (value.contains("audio") && !value["audio"].is_null()) ref["audio"] = media_ref(value["audio"]);
    return ref;
  }
  return value;
}

json media_refs(std::string_view kind, const json& inputs) {
  const auto* keys = detail::media_inputs(kind);
  if (keys == nullptr || !inputs.is_object()) return inputs;
  json converted = inputs;
  for (const auto& key : *keys) {
    if (converted.contains(key)) converted[key] = media_ref(converted[key]);
  }
  return converted;
}

template <typename O>
detail::Resolved resolve_binary(const O& options, const std::string& backend) {
  detail::ResolveOptions resolve;
  resolve.binary_dir = options.binary_dir;
  resolve.prune_binaries = options.prune_binaries;
  resolve.download = options.download;
  resolve.on_download = options.on_download;
  resolve.stop = options.stop_token;
  try {
    return detail::resolve(resolve, backend);
  } catch (const detail::Stopped&) {
    throw GGenError("CANCELLED", "the start was stopped");
  }
}

template <typename O>
std::vector<std::string> local_args(const O& options, const std::string& backend, detail::Env& env) {
  std::vector<std::string> args;
  for (const auto& dir : options.model_dirs) args.insert(args.end(), {"--model-dir", detail::to_utf8(dir)});
  args.insert(args.end(), {"--backend", backend});
  if (options.device) args.insert(args.end(), {"--device", std::to_string(*options.device)});
  if (!options.engine.empty()) args.insert(args.end(), {"--engine", options.engine});
  if (!options.download) args.push_back("--offline");
  if (options.hf_token) env.emplace_back("HF_TOKEN", *options.hf_token);
  if (options.civitai_token) env.emplace_back("CIVITAI_TOKEN", *options.civitai_token);
  return args;
}

void api_key_env(const std::optional<std::string>& api_key, detail::Env& env) {
  if (!api_key) return;
  env.emplace_back("GGEN_API_KEY", *api_key);
}

void check_api_key(const std::optional<std::string>& api_key) {
  if (api_key && api_key->empty()) throw GGenError("INPUT_INVALID", "api_key: empty", "api_key");
}

void check_name(const std::string& name, const std::string& field) {
  bool valid = !name.empty() && name.size() <= 32 && std::all_of(name.begin(), name.end(), [](char c) {
    return (c >= 'a' && c <= 'z') || (c >= '0' && c <= '9') || c == '-';
  });
  if (!valid) throw GGenError("INPUT_INVALID", field + ": expected 1 to 32 of a-z, 0-9 and -", field);
}

void check_runpod(const RunpodOptions& runpod) {
  if (runpod.gpu.empty() ||
      std::any_of(runpod.gpu.begin(), runpod.gpu.end(), [](const auto& g) { return g.empty(); })) {
    throw GGenError("INPUT_INVALID", "runpod.gpu: expected GPU IDs", "runpod.gpu");
  }
  if (runpod.name) check_name(*runpod.name, "runpod.name");
  for (auto [field, value, least] : {std::tuple{"container_disk", runpod.container_disk, 1},
                                     std::tuple{"unused_timeout", runpod.unused_timeout, 60}}) {
    if (value && *value < least) {
      auto name = std::string("runpod.") + field;
      throw GGenError("INPUT_INVALID", name + ": expected an integer of at least " + std::to_string(least), name);
    }
  }
}

std::vector<std::string> runpod_args(const Options& options, detail::Env& env) {
  const auto& runpod = *options.runpod;
  auto name = runpod.name;
  if (!name) {
    name = detail::random_uuid();
    name->erase(std::remove(name->begin(), name->end(), '-'), name->end());
    name->resize(16);
  }
  std::vector<std::string> args{"--runpod-name=" + *name};
  for (const auto& gpu : runpod.gpu) args.push_back("--runpod-gpu=" + gpu);
  if (runpod.container_disk) args.push_back("--runpod-container-disk=" + std::to_string(*runpod.container_disk));
  if (runpod.unused_timeout) args.push_back("--runpod-unused-timeout=" + std::to_string(*runpod.unused_timeout));
  if (runpod.api_key) env.emplace_back("RUNPOD_API_KEY", *runpod.api_key);
  api_key_env(options.api_key, env);
  if (options.hf_token) env.emplace_back("HF_TOKEN", *options.hf_token);
  if (options.civitai_token) env.emplace_back("CIVITAI_TOKEN", *options.civitai_token);
  return args;
}

Instance instance_of(const json& value) {
  auto text = [&](const char* key) {
    return value.contains(key) && value[key].is_string() ? value[key].get<std::string>() : std::string();
  };
  Instance instance{text("provider"), text("id"),        text("name"), text("gpu"),
                    text("status"),   text("createdAt"), text("url"),  std::nullopt};
  if (value.contains("jobs") && value["jobs"].is_number_integer()) instance.jobs = value["jobs"].get<std::int64_t>();
  return instance;
}

template <typename O>
std::vector<Instance> instances_command(const O& options, std::vector<std::string> args) {
  auto resolved = resolve_binary(options, detail::relay_backend());
  detail::Env env;
  if (options.runpod_api_key) env.emplace_back("RUNPOD_API_KEY", *options.runpod_api_key);
  args.insert(args.begin(), "instances");
  auto command = detail::to_utf8(resolved.path);
  for (const auto& a : args) command += " " + a;
  if (options.stop_token.stop_requested()) throw GGenError("CANCELLED", command + " was stopped");
  detail::Captured captured;
  try {
    captured = detail::capture(resolved.path, args, options.stop_token, env);
  } catch (const std::system_error& e) {
    throw GGenError("PROCESS_EXITED", command + ": " + e.what());
  }
  if (options.stop_token.stop_requested()) throw GGenError("CANCELLED", command + " was stopped");
  auto printed = json::parse(captured.out, nullptr, false);
  if (!captured.status.success()) {
    auto tail = captured.err.size() > 8192 ? captured.err.substr(captured.err.size() - 8192) : captured.err;
    if (printed.is_object() && printed.contains("error") && printed["error"].is_object()) {
      throw detail::error_of(printed["error"], {}, tail);
    }
    throw GGenError("PROCESS_EXITED", command + " exited" + captured.status.describe(), std::nullopt, {}, tail);
  }
  if (!printed.is_array())
    throw GGenError("PROCESS_EXITED", command + " printed no instances", std::nullopt, {}, captured.err);
  std::vector<Instance> instances;
  for (const auto& value : printed) instances.push_back(instance_of(value));
  return instances;
}

}  // namespace

GGen GGen::open(Options options) {
  auto output_args = [&](std::vector<std::string>& args) {
    if (options.output_ttl) args.push_back("--output-ttl=" + std::to_string(*options.output_ttl));
  };
  bool runpod = options.runpod.has_value();
  bool relay = !runpod && options.url.has_value();
  std::vector<std::string> misplaced;
  auto misplace = [&](bool set, const char* name) {
    if (set) misplaced.push_back(name);
  };
  if (runpod) {
    misplace(options.url.has_value(), "url");
  } else if (!relay) {
    misplace(options.api_key.has_value(), "api_key");
  }
  if (runpod || relay) {
    misplace(!options.model_dirs.empty(), "model_dirs");
    misplace(!options.backend.empty(), "backend");
    misplace(options.device.has_value(), "device");
  }
  if (relay) {
    misplace(options.hf_token.has_value(), "hf_token");
    misplace(options.civitai_token.has_value(), "civitai_token");
  }
  if (runpod || relay) misplace(!options.engine.empty(), "engine");
  if (!runpod) misplace(static_cast<bool>(options.on_provision), "on_provision");
  const char* where = runpod ? "without runpod" : relay ? "without url" : "with url or runpod";
  if (!misplaced.empty()) {
    std::string names;
    for (const auto& name : misplaced) names += (names.empty() ? "" : ", ") + name;
    throw GGenError("INPUT_INVALID", names + ": only " + where, misplaced[0]);
  }
  check_api_key(options.api_key);
  if (runpod) check_runpod(*options.runpod);

  auto resolved = resolve_binary(options, runpod || relay ? detail::relay_backend() : options.backend);
  std::vector<std::string> args;
  detail::Env env;
  if (runpod) {
    args = runpod_args(options, env);
    output_args(args);
    return GGen(
        detail::Session::start(resolved.path, args, env, options.stop_token, true, std::move(options.on_provision)));
  }
  if (relay) {
    args.insert(args.end(), {"--url", *options.url});
    api_key_env(options.api_key, env);
  } else {
    args = local_args(options, resolved.backend, env);
  }
  output_args(args);
  return GGen(detail::Session::start(resolved.path, args, env, options.stop_token));
}

GGenServer GGen::serve(ServeOptions options) {
  check_api_key(options.api_key);
  auto resolved = resolve_binary(options, options.backend);
  detail::Env env;
  auto args = local_args(options, resolved.backend, env);
  if (!options.host.empty()) args.insert(args.end(), {"--host", options.host});
  if (options.port) args.insert(args.end(), {"--port", std::to_string(*options.port)});
  api_key_env(options.api_key, env);
  return GGenServer(detail::Server::start(resolved.path, resolved.backend, args, env, options.stop_token));
}

std::vector<Device> GGen::devices(DevicesOptions options) {
  detail::ResolveOptions resolve;
  resolve.binary_dir = options.binary_dir;
  resolve.prune_binaries = options.prune_binaries;
  resolve.download = options.download;
  resolve.on_download = options.on_download;
  resolve.stop = options.stop_token;
  try {
    return detail::list_devices(resolve);
  } catch (const detail::Stopped&) {
    throw GGenError("CANCELLED", "listing the devices was stopped");
  }
}

std::vector<Instance> GGen::instances(InstancesOptions options) { return instances_command(options, {"list"}); }

std::vector<Instance> GGen::stop_instances(StopInstancesOptions options) {
  for (const auto& name : options.names) check_name(name, "names");
  std::vector<std::string> args{"stop"};
  if (options.force) args.push_back("--force");
  args.push_back("--");
  args.insert(args.end(), options.names.begin(), options.names.end());
  return instances_command(options, std::move(args));
}

void GGen::bundle(BundleOptions options) {
  detail::BundleRunner runner;
  runner.backend = detail::relay_backend();
  detail::bundle(std::move(options), runner);
}

void detail::bundle(BundleOptions options, const BundleRunner& runner) {
  if (options.binary_dir.empty() != options.backends.empty()) {
    throw GGenError("INPUT_INVALID", "binary_dir, backends: only together",
                    options.binary_dir.empty() ? "binary_dir" : "backends");
  }
  auto stop = options.stop_token;
  if (stop.stop_requested()) throw GGenError("CANCELLED", "the bundle was stopped");
  if (!options.binary_dir.empty()) {
    ResolveOptions resolve;
    resolve.binary_dir = runner.binary_dir;
    resolve.releases = runner.releases;
    resolve.stop = stop;
    auto platform = options.platform.empty() ? detail::platform() : options.platform;
    try {
      place_binaries(resolve, runner.backend, platform, options.backends, options.binary_dir);
    } catch (const Stopped&) {
      throw GGenError("CANCELLED", "the bundle was stopped");
    }
  }
  if (options.models.empty()) return;
  Options open;
  open.binary_dir = runner.binary_dir;
  open.backend = runner.backend;
  open.engine = runner.engine;
  open.model_dirs = std::move(options.model_dirs);
  open.hf_token = std::move(options.hf_token);
  open.civitai_token = std::move(options.civitai_token);
  open.stop_token = stop;
  auto ggen = GGen::open(std::move(open));
  for (const auto& model : options.models) {
    FetchOptions fetch;
    fetch.components = model.components;
    fetch.verify = options.verify;
    fetch.stop_token = stop;
    if (options.on_progress) {
      fetch.on_progress = [&on_progress = options.on_progress, &model](const Progress& p) {
        on_progress(model.kind, p);
      };
    }
    ggen.fetch(model.kind, std::move(fetch));
  }
  ggen.close();
}

GGen::GGen(std::shared_ptr<detail::Session> session) : session_(std::move(session)) {}

GGen::GGen(GGen&&) noexcept = default;

GGen& GGen::operator=(GGen&& other) noexcept {
  if (this != &other) {
    GGen old(std::move(*this));
    session_ = std::move(other.session_);
  }
  return *this;
}

GGen::~GGen() {
  if (!session_) return;
  if (session_->on_reader_thread()) {
    session_->abandon();
    return;
  }
  try {
    session_->close();
  } catch (...) {
  }
}

Result GGen::run(std::string_view kind, RunOptions options) {
  session_->check_waiting();
  return submit(kind, std::move(options)).result();
}

Job GGen::submit(std::string_view kind, RunOptions options) {
  json request{{"kind", kind}, {"inputs", media_refs(kind, options.inputs)}};
  if (!options.components.is_null()) request["components"] = options.components;
  if (!options.formats.is_null()) request["formats"] = options.formats;
  return submit_request(std::move(request), std::move(options.id), std::move(options.on_progress),
                        std::move(options.on_log), options.stop_token);
}

void GGen::fetch(std::string_view kind, FetchOptions options) {
  session_->check_waiting();
  submit_fetch(kind, std::move(options)).result();
}

Job GGen::submit_fetch(std::string_view kind, FetchOptions options) {
  json model{{"kind", kind}};
  if (!options.components.is_null()) model["components"] = options.components;
  json request{{"kind", "fetch"}, {"model", std::move(model)}};
  if (options.verify) request["verify"] = true;
  return submit_request(std::move(request), std::move(options.id), std::move(options.on_progress),
                        std::move(options.on_log), options.stop_token);
}

Job GGen::submit_request(json request, std::string id, std::function<void(const Progress&)> on_progress,
                         std::function<void(const LogRecord&)> on_log, std::stop_token stop_token) {
  if (id.empty()) id = detail::random_uuid();
  std::weak_ptr<detail::Session> weak = session_;
  auto convert = [weak](const json& message) {
    auto session = weak.lock();
    if (!session) throw GGenError("PROCESS_EXITED", "the session is gone");
    std::map<std::string, Output, std::less<>> outputs;
    if (message.contains("outputs") && !message["outputs"].is_null()) {
      for (const auto& output : message["outputs"].get_ref<const json::array_t&>()) {
        auto converted = session->to_output(output);
        auto name = converted.name;
        outputs.emplace(std::move(name), std::move(converted));
      }
    }
    return Result(std::move(outputs), message.value("request", json::object()));
  };
  return Job(session_->submit(id, request, std::move(on_progress), std::move(on_log), convert, stop_token));
}

json GGen::health() { return session_->health(); }

const std::string& GGen::backend() const { return session_->backend(); }

std::int64_t GGen::pid() const { return session_->pid(); }

void GGen::close() { session_->close(); }

bool GGen::closed() const { return session_->closed(); }

bool GGen::exited() const { return session_->has_exited(); }

}  // namespace ggen
