#pragma once

#include <array>
#include <cstdint>
#include <filesystem>
#include <fstream>
#include <functional>
#include <map>
#include <memory>
#include <nlohmann/json.hpp>
#include <optional>
#include <stdexcept>
#include <stop_token>
#include <string>
#include <string_view>
#include <vector>

#include "ggen/version.hpp"

namespace ggen {

using json = nlohmann::json;

namespace detail {
class Session;
class Server;
class Moves;
struct JobState;
}  // namespace detail

// One line of a job log.
struct LogRecord {
  std::string level;
  std::string message;

  bool operator==(const LogRecord&) const = default;
};

// Every failure of this package. `code` is the server's `ErrorCode`, `BINARY_UNAVAILABLE`,
// `PROCESS_EXITED` or `CANCELLED`.
class GGenError : public std::runtime_error {
 public:
  GGenError(std::string code, const std::string& message, std::optional<std::string> field = std::nullopt,
            std::vector<LogRecord> log = {}, std::string process_stderr = {});

  const std::string& code() const noexcept { return code_; }
  // The request key the error is about, such as `inputs.width`.
  const std::optional<std::string>& field() const noexcept { return field_; }
  // The log of a failed job.
  const std::vector<LogRecord>& log() const noexcept { return log_; }
  // The end of the child's stderr, for `PROCESS_EXITED` and a failed start.
  const std::string& process_stderr() const noexcept { return stderr_; }

 private:
  std::string code_;
  std::optional<std::string> field_;
  std::vector<LogRecord> log_;
  std::string stderr_;
};

// A job's `status`. `queue_position` is set while queued; `fraction` is the progress of `status`
// from 0 to 1, unset while unknown.
struct Progress {
  std::string status;
  std::optional<std::int64_t> queue_position;
  std::optional<double> fraction;
};

// A device of a backend, as `ggen devices` lists it. `memory_total` is in bytes.
struct Device {
  std::string backend;
  int index = 0;
  std::string name;
  std::optional<std::int64_t> memory_total;

  bool operator==(const Device&) const = default;
};

struct DownloadProgress {
  std::string backend;
  std::int64_t completed = 0;
  std::int64_t total = 0;
};

// The audio track of a video.
struct AudioTrack {
  int sample_rate = 0;
  int channels = 0;
};

// A part of a transcript: a word, a character, a tokenizer piece or a speaker's turn by the family
// and the language. `start` and `end` are seconds from the start of the audio. `speaker` is unset
// when the family does not tell speakers apart.
struct TranscriptSpan {
  std::string text;
  double start = 0;
  double end = 0;
  std::optional<std::string> speaker;

  bool operator==(const TranscriptSpan&) const = default;
};

// The contents of a `transcript` output. `language` is unset when no speech was heard.
struct Transcript {
  std::string text;
  std::optional<std::string> language;
  std::vector<TranscriptSpan> spans;

  bool operator==(const Transcript&) const = default;
};

// The contents of a `beats` output: each beat's time in seconds from the start of the audio, and
// the beats that start a bar, in order.
struct Beats {
  std::vector<double> beats;
  std::vector<double> downbeats;

  bool operator==(const Beats&) const = default;
};

// The contents of an `intrinsics` output: the 3×3 camera matrix in pixels, row by row, with the
// center of the top-left pixel at (0.5, 0.5).
struct Intrinsics {
  std::array<std::array<double, 3>, 3> matrix{};

  bool operator==(const Intrinsics&) const = default;
};

// The contents of an `embedding` output: a unit vector, so the dot product of two is their cosine
// similarity.
struct Embedding {
  std::vector<double> vector;

  bool operator==(const Embedding&) const = default;
};

// The region [x0, x1) × [y0, y1) in an image, in pixels.
struct Box {
  int x0 = 0;
  int y0 = 0;
  int x1 = 0;
  int y1 = 0;

  bool operator==(const Box&) const = default;
};

// An object found in an image: its region, the name of its class and a score from 0 to 1.
struct Detection {
  Box box;
  std::string label;
  double score = 0;

  bool operator==(const Detection&) const = default;
};

// The contents of a `detections` output, by descending score.
struct Detections {
  std::vector<Detection> detections;

  bool operator==(const Detections&) const = default;
};

// The frames [start, end) of a video.
struct Shot {
  int start = 0;
  int end = 0;

  bool operator==(const Shot&) const = default;
};

// The contents of a `shots` output: the frame rate of the video and its shots, in order.
struct Shots {
  double fps = 0;
  std::vector<Shot> shots;

  bool operator==(const Shots&) const = default;
};

// Where an object is in a frame of a video.
struct TrackedBox {
  int frame = 0;
  double score = 0;
  Box box;

  bool operator==(const TrackedBox&) const = default;
};

// An object followed through a video: the name of its class and its boxes, by frame.
struct ObjectTrack {
  int id = 0;
  std::string label;
  std::vector<TrackedBox> boxes;

  bool operator==(const ObjectTrack&) const = default;
};

// The contents of a `tracks` output: the frame rate of the video and its objects, by `id`.
struct Tracks {
  double fps = 0;
  std::vector<ObjectTrack> tracks;

  bool operator==(const Tracks&) const = default;
};

// A point of a body, in pixels from the top left of the image. At a `score` of 0 or below, `x` and `y`
// have no meaning.
struct Keypoint {
  double x = 0;
  double y = 0;
  double score = 0;

  bool operator==(const Keypoint&) const = default;
};

// A person in an image: the 133 keypoints of COCO-WholeBody in its order.
struct Pose {
  std::vector<Keypoint> keypoints;

  bool operator==(const Pose&) const = default;
};

// The contents of a `poses` output: the people, in the order of the boxes given.
struct Poses {
  std::vector<Pose> poses;

  bool operator==(const Poses&) const = default;
};

// A point of a face, in pixels from the top left of the image.
struct Landmark {
  double x = 0;
  double y = 0;

  bool operator==(const Landmark&) const = default;
};

// A face found in an image. `landmarks` are, in order, the subject's right eye, left eye, nose tip, right mouth corner
// and left mouth corner.
struct Face {
  Box box;
  std::vector<Landmark> landmarks;
  double score = 0;

  bool operator==(const Face&) const = default;
};

// The contents of a `faces` output: the faces, by descending score.
struct Faces {
  std::vector<Face> faces;

  bool operator==(const Faces&) const = default;
};

// The contents of a `caption` output: what the image or video shows, in English.
struct Caption {
  std::string text;

  bool operator==(const Caption&) const = default;
};

// How likely a class is, from 0 to 1.
struct ClassScore {
  std::string label;
  double score = 0;

  bool operator==(const ClassScore&) const = default;
};

// The contents of a `classes` output: every class of the model, by descending score.
struct Classes {
  std::vector<ClassScore> classes;

  bool operator==(const Classes&) const = default;
};

// Where a point is in a frame of a video, in pixels from the top left. Where it is not `visible`, its place is a guess.
struct TrackedPoint {
  double x = 0;
  double y = 0;
  bool visible = false;

  bool operator==(const TrackedPoint&) const = default;
};

// Where a point goes through a video, by frame.
struct Trajectory {
  std::vector<TrackedPoint> positions;

  bool operator==(const Trajectory&) const = default;
};

// The contents of a `trajectories` output: one trajectory for each point given, in its order.
struct Trajectories {
  double fps = 0;
  std::vector<Trajectory> trajectories;

  bool operator==(const Trajectories&) const = default;
};

// The camera that a frame was taken with: the 3×3 `intrinsics` as in `Intrinsics`, and the 3×4 `extrinsics` [R | t],
// with which the point p of the world is at R p + t from the camera. Both are row by row.
struct Camera {
  std::array<std::array<double, 3>, 3> intrinsics{};
  std::array<std::array<double, 4>, 3> extrinsics{};

  bool operator==(const Camera&) const = default;
};

// The contents of a `cameras` output: the camera of each frame of a video.
struct Cameras {
  double fps = 0;
  std::vector<Camera> cameras;

  bool operator==(const Cameras&) const = default;
};

void to_json(json& j, const TranscriptSpan& span);
void from_json(const json& j, TranscriptSpan& span);
void to_json(json& j, const Transcript& transcript);
void from_json(const json& j, Transcript& transcript);
void to_json(json& j, const Beats& beats);
void from_json(const json& j, Beats& beats);
void to_json(json& j, const Intrinsics& intrinsics);
void from_json(const json& j, Intrinsics& intrinsics);
void to_json(json& j, const Embedding& embedding);
void from_json(const json& j, Embedding& embedding);
void to_json(json& j, const Box& box);
void from_json(const json& j, Box& box);
void to_json(json& j, const Detection& detection);
void from_json(const json& j, Detection& detection);
void to_json(json& j, const Detections& detections);
void from_json(const json& j, Detections& detections);
void to_json(json& j, const Shot& shot);
void from_json(const json& j, Shot& shot);
void to_json(json& j, const Shots& shots);
void from_json(const json& j, Shots& shots);
void to_json(json& j, const TrackedBox& box);
void from_json(const json& j, TrackedBox& box);
void to_json(json& j, const ObjectTrack& track);
void from_json(const json& j, ObjectTrack& track);
void to_json(json& j, const Tracks& tracks);
void from_json(const json& j, Tracks& tracks);
void to_json(json& j, const Keypoint& keypoint);
void from_json(const json& j, Keypoint& keypoint);
void to_json(json& j, const Pose& pose);
void from_json(const json& j, Pose& pose);
void to_json(json& j, const Poses& poses);
void from_json(const json& j, Poses& poses);
void to_json(json& j, const Landmark& landmark);
void from_json(const json& j, Landmark& landmark);
void to_json(json& j, const Face& face);
void from_json(const json& j, Face& face);
void to_json(json& j, const Faces& faces);
void from_json(const json& j, Faces& faces);
void to_json(json& j, const Caption& caption);
void from_json(const json& j, Caption& caption);
void to_json(json& j, const ClassScore& score);
void from_json(const json& j, ClassScore& score);
void to_json(json& j, const Classes& classes);
void from_json(const json& j, Classes& classes);
void to_json(json& j, const TrackedPoint& point);
void from_json(const json& j, TrackedPoint& point);
void to_json(json& j, const Trajectory& trajectory);
void from_json(const json& j, Trajectory& trajectory);
void to_json(json& j, const Trajectories& trajectories);
void from_json(const json& j, Trajectories& trajectories);
void to_json(json& j, const Camera& camera);
void from_json(const json& j, Camera& camera);
void to_json(json& j, const Cameras& cameras);
void from_json(const json& j, Cameras& cameras);

// An output of a job. `image`, `audio`, `video`, `transcript`, `beats`, `raster`, `intrinsics`,
// `embedding`, `detections`, `shots`, `tracks`, `poses`, `faces`, `caption`, `classes`, `trajectories` and `cameras`
// are files, removed after `output_ttl` or at `close` unless saved; `images` holds one `image` per frame in `items`. A
// `raster` holds float32 values without a header, `channels` per pixel, row by row from the top left; for video, frame
// after frame.
class Output {
 public:
  std::string name;
  // `image`, `images`, `audio`, `video`, `transcript`, `beats`, `raster`, `intrinsics`,
  // `embedding`, `detections`, `shots`, `tracks`, `poses`, `faces`, `caption`, `classes`, `trajectories` or `cameras`.
  std::string type;
  std::string media_type;
  std::int64_t size = 0;
  std::string sha256;
  std::optional<int> width;
  std::optional<int> height;
  std::optional<double> fps;
  // The number of frames of `video`, `images` and the `raster` of a video.
  std::optional<int> count;
  std::optional<int> sample_rate;
  std::optional<int> channels;
  // `float32`, `little` and `hwc` for `raster`.
  std::optional<std::string> dtype;
  std::optional<std::string> byte_order;
  std::optional<std::string> layout;
  // The audio track of `video`, if any.
  std::optional<AudioTrack> audio;
  std::vector<Output> items;

  // The absolute path of the file. Throws `std::filesystem::filesystem_error` once another output
  // was saved over it.
  std::filesystem::path file() const;
  std::vector<std::uint8_t> bytes() const;
  std::ifstream open() const;
  // Moves the file to `path`, copying it across file systems, and returns its absolute path.
  // `file()` returns it afterwards, also in the result of a resubmitted job.
  std::filesystem::path save(const std::filesystem::path& path) const;
  // Parses the file of a `transcript`.
  Transcript read_transcript() const;
  // Parses the file of a `beats`.
  Beats read_beats() const;
  // Parses the file of an `intrinsics`.
  Intrinsics read_intrinsics() const;
  // Parses the file of an `embedding`.
  Embedding read_embedding() const;
  // Parses the file of a `detections`.
  Detections read_detections() const;
  // Parses the file of a `shots`.
  Shots read_shots() const;
  // Parses the file of a `tracks`.
  Tracks read_tracks() const;
  // Parses the file of a `poses`.
  Poses read_poses() const;
  // Parses the file of a `faces`.
  Faces read_faces() const;
  // Parses the file of a `caption`.
  Caption read_caption() const;
  // Parses the file of a `classes`.
  Classes read_classes() const;
  // Parses the file of a `trajectories`.
  Trajectories read_trajectories() const;
  // Parses the file of a `cameras`.
  Cameras read_cameras() const;

 private:
  friend class detail::Session;
  std::string origin_;
  std::shared_ptr<detail::Moves> moves_;
};

// The outputs of a job by name, and `request`, the request as run, with defaults and `seed`
// filled in.
class Result {
 public:
  Result() = default;
  Result(std::map<std::string, Output, std::less<>> outputs, json request);

  // Throws `std::out_of_range` for a name the result lacks.
  const Output& at(std::string_view name) const;
  const Output* find(std::string_view name) const;
  bool contains(std::string_view name) const { return find(name) != nullptr; }
  const std::map<std::string, Output, std::less<>>& outputs() const { return outputs_; }
  const json& request() const { return request_; }

 private:
  std::map<std::string, Output, std::less<>> outputs_;
  json request_;
};

// The keys of `inputs`, `params`, `formats` and `components` are those of the request JSON. A
// media input is a file path. `on_progress` and `on_log` run on the thread that reads the session;
// one that throws cancels its job, which then fails with that exception. A stop request on
// `stop_token` cancels the job. `id` is the job ID, a random UUID when empty.
struct RunOptions {
  json inputs = json::object();
  json params = json::object();
  json formats = nullptr;
  json components = nullptr;
  std::string id{};
  std::function<void(const Progress&)> on_progress{};
  std::function<void(const LogRecord&)> on_log{};
  std::stop_token stop_token{};
};

struct FetchOptions {
  json components = nullptr;
  std::string id{};
  std::function<void(const Progress&)> on_progress{};
  std::function<void(const LogRecord&)> on_log{};
  std::stop_token stop_token{};
  // Computes the SHA-256 of each weight already in the model dirs instead of trusting its record.
  bool verify = false;
};

// A submitted job.
class Job {
 public:
  const std::string& id() const;
  // Waits for the job to end; returns its result, or throws its `GGenError`. A cancelled job
  // throws the code `CANCELLED`.
  Result result() const;
  bool done() const;
  // Asks the session to cancel the job. Does nothing once the job ended.
  void cancel() const;

 private:
  friend class GGen;
  explicit Job(std::shared_ptr<detail::JobState> state) : state_(std::move(state)) {}
  std::shared_ptr<detail::JobState> state_;
};

// A Runpod Pod to relay a session to. `gpu` holds GPU IDs, such as `NVIDIA A40`, tried in order until one can be
// placed. The Pod is `ggen-<name>`, and a session of the same `name` reuses it; `name` defaults to a random one.
// `container_disk` is the GB of the Pod's container disk, which holds the weights, defaulting to 100.
// `unused_timeout` is the seconds the Pod stays once no session or job uses it, at least 60, defaulting to 300; a
// reused Pod keeps the value it was created with. `api_key` defaults to the `RUNPOD_API_KEY` environment variable.
struct RunpodOptions {
  std::vector<std::string> gpu{};
  std::optional<std::string> name{};
  std::optional<int> container_disk{};
  std::optional<int> unused_timeout{};
  std::optional<std::string> api_key{};
};

// The start of a session's instance: `status` is `creating` the instance, `starting` its container or `waiting` for
// its server; `elapsed_ms` is since the session started.
struct Provision {
  std::string name;
  std::string status;
  std::int64_t elapsed_ms = 0;
};

// An instance a session started on a GPU cloud, as `ggen instances list` gives it. `provider` is `runpod`, `id` the
// provider's ID of the instance and `name` the session's name. `url` is the URL of its server, for opening a session
// with `url`. `jobs` counts queued and running jobs, unset when its server does not answer.
struct Instance {
  std::string provider;
  std::string id;
  std::string name;
  std::string gpu;
  std::string status;
  std::string created_at;
  std::string url;
  std::optional<std::int64_t> jobs;
};

// `model_dirs` are `--model-dir`, defaulting to the binary's default. The binaries go to
// `<binary_dir>/<server_version>`; `binary_dir` defaults to `<cache>/bin`. `prune_binaries = false`
// keeps the other versions' directories in `binary_dir` after downloading a binary. An empty
// `backend`, or `auto`, runs the first of cuda, rocm, vulkan and cpu whose device `GGen::devices`
// lists; Metal on macOS arm64. `device` is the index of a device of the backend. `download = false`
// downloads neither the binary nor weights; with `url`, only the binary. `engine = "fake"` runs
// jobs without an engine or weights. `hf_token` is passed to the process as `HF_TOKEN`, and
// `civitai_token` as `CIVITAI_TOKEN`. `url` and `api_key` name a `ggen serve` to relay jobs to.
// `on_download` receives the progress of a binary download. A stop request on `stop_token` stops
// the download and the start. `runpod` relays jobs to a `ggen serve` on a Runpod Pod it starts, with `hf_token` and
// `civitai_token` passed to the Pod, and `api_key` as the `GGEN_API_KEY` of the Pod's server, defaulting to a new Pod's
// random key, or a reused Pod's own; `on_provision` receives its start until the Pod's server answers, on the thread
// that reads the session, and one that throws fails `open` and ends the session. `output_ttl` is the seconds a finished
// job and its unsaved outputs last, defaulting to 3600.
struct Options {
  std::vector<std::filesystem::path> model_dirs{};
  std::filesystem::path binary_dir{};
  std::string backend{};
  std::optional<int> device{};
  bool download = true;
  std::string engine{};
  std::optional<std::string> hf_token{};
  std::optional<std::string> url{};
  std::optional<std::string> api_key{};
  std::function<void(const DownloadProgress&)> on_download{};
  std::stop_token stop_token{};
  bool prune_binaries = true;
  std::optional<std::string> civitai_token{};
  std::optional<RunpodOptions> runpod{};
  std::function<void(const Provision&)> on_provision{};
  std::optional<int> output_ttl{};
};

// Runs a `ggen serve` of this machine, with the options of a local `Options`. `host`, an IP
// address, defaults to `127.0.0.1`; `port` defaults to 0, a free port. `api_key` is the bearer
// token every request must carry.
struct ServeOptions {
  std::vector<std::filesystem::path> model_dirs{};
  std::filesystem::path binary_dir{};
  std::string backend{};
  std::optional<int> device{};
  bool download = true;
  std::string engine{};
  std::optional<std::string> hf_token{};
  std::string host{};
  std::optional<int> port{};
  std::optional<std::string> api_key{};
  std::function<void(const DownloadProgress&)> on_download{};
  std::stop_token stop_token{};
  bool prune_binaries = true;
  std::optional<std::string> civitai_token{};
};

struct DevicesOptions {
  std::filesystem::path binary_dir{};
  bool download = true;
  std::function<void(const DownloadProgress&)> on_download{};
  std::stop_token stop_token{};
  bool prune_binaries = true;
};

// The binary options of `DevicesOptions`. `runpod_api_key` defaults to the `RUNPOD_API_KEY` environment variable.
struct InstancesOptions {
  std::filesystem::path binary_dir{};
  bool download = true;
  std::function<void(const DownloadProgress&)> on_download{};
  std::stop_token stop_token{};
  bool prune_binaries = true;
  std::optional<std::string> runpod_api_key{};
};

// `names` are the instances to stop, every one when empty. `force` stops instances with queued or running jobs too.
struct StopInstancesOptions {
  std::vector<std::string> names{};
  bool force = false;
  std::filesystem::path binary_dir{};
  bool download = true;
  std::function<void(const DownloadProgress&)> on_download{};
  std::stop_token stop_token{};
  bool prune_binaries = true;
  std::optional<std::string> runpod_api_key{};
};

// A kind with the components that replace its defaults.
struct Model {
  std::string kind;
  json components = nullptr;

  Model(std::string kind, json components = nullptr) : kind(std::move(kind)), components(std::move(components)) {}
  Model(const char* kind) : kind(kind) {}
};

// What to ship with an app. `models` have their weights fetched to `model_dirs`, which default to
// the binary's default. With `binary_dir`, the binaries of `backends` for `platform`,
// `linux-x86_64`, `linux-arm64`, `windows-x86_64` or `darwin-arm64`, defaulting to this
// machine's, go to `<binary_dir>/<server_version>`; the two come together. `hf_token` is passed to
// the process as `HF_TOKEN`, and `civitai_token` as `CIVITAI_TOKEN`. `on_progress` receives the
// progress of each fetch with its kind. A stop request on `stop_token` stops the bundle. `verify`
// computes the SHA-256 of each weight already in `model_dirs` instead of trusting its record.
struct BundleOptions {
  std::vector<Model> models{};
  std::string platform{};
  std::vector<std::string> backends{};
  std::filesystem::path binary_dir{};
  std::vector<std::filesystem::path> model_dirs{};
  std::optional<std::string> hf_token{};
  std::function<void(const std::string& kind, const Progress&)> on_progress{};
  std::stop_token stop_token{};
  bool verify = false;
  std::optional<std::string> civitai_token{};
};

// One `ggen serve` process, which lives until `close`, destruction or its own exit.
class GGenServer {
 public:
  GGenServer(GGenServer&&) noexcept;
  GGenServer& operator=(GGenServer&&) noexcept;
  GGenServer(const GGenServer&) = delete;
  GGenServer& operator=(const GGenServer&) = delete;
  // Closes the server.
  ~GGenServer();

  const std::string& backend() const;
  // The address it listens on.
  const std::string& host() const;
  int port() const;
  // The URL to pass to `GGen::open`: the loopback address when it listens on every address.
  const std::string& url() const;
  std::int64_t pid() const;
  // Waits for the process to exit. Returns after `close` or a clean exit; throws `PROCESS_EXITED`
  // otherwise.
  void wait();
  // Cancels unfinished jobs and waits for the process to exit.
  void close();

 private:
  friend class GGen;
  explicit GGenServer(std::shared_ptr<detail::Server> server);

  std::shared_ptr<detail::Server> server_;
};

// Runs jobs in a `ggen session` child process, which lives until `close` or destruction.
class GGen {
 public:
  // Resolves the binary, starts `ggen session` and waits until it is ready.
  static GGen open(Options options = {});
  // Resolves the binary as `open` does, starts `ggen serve` and waits until it listens.
  static GGenServer serve(ServeOptions options = {});
  // The devices of the backends this machine can run, as `ggen devices`.
  static std::vector<Device> devices(DevicesOptions options = {});
  // The instances that sessions started on GPU clouds, as `ggen instances list`, with the CPU binary of this machine,
  // Metal on macOS arm64.
  static std::vector<Instance> instances(InstancesOptions options = {});
  // Stops the instances no session or job uses, or every one with `force`, as `ggen instances stop`, and returns those
  // it stopped.
  static std::vector<Instance> stop_instances(StopInstancesOptions options = {});
  // Writes the binaries of `backends` to `<binary_dir>/<server_version>` and the weights of `models` to
  // `model_dirs`, with the CPU binary of this machine, Metal on macOS arm64.
  static void bundle(BundleOptions options);

  GGen(GGen&&) noexcept;
  GGen& operator=(GGen&&) noexcept;
  GGen(const GGen&) = delete;
  GGen& operator=(const GGen&) = delete;
  // Closes the session.
  ~GGen();

  // Runs a job and waits for it.
  Result run(std::string_view kind, RunOptions options = {});
  // Submits a job and returns at once.
  Job submit(std::string_view kind, RunOptions options = {});
  // Downloads the weights `kind` loads, the defaults with `components` in their place, without
  // running the model, and waits for it.
  void fetch(std::string_view kind, FetchOptions options = {});
  Job submit_fetch(std::string_view kind, FetchOptions options = {});

  // The backend, the device that runs jobs, the devices with their free memory, and the loaded
  // model.
  json health();
  const std::string& backend() const;
  std::int64_t pid() const;
  // Cancels unfinished jobs, removes unsaved outputs and waits for the process to exit.
  void close();
  bool closed() const;
  // Whether the process has exited; after that, every job fails.
  bool exited() const;

 private:
  explicit GGen(std::shared_ptr<detail::Session> session);
  Job submit_request(json request, std::string id, std::function<void(const Progress&)> on_progress,
                     std::function<void(const LogRecord&)> on_log, std::stop_token stop_token);

  std::shared_ptr<detail::Session> session_;
};

}  // namespace ggen
