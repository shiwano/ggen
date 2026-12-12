#include "ggen/ggen.hpp"

#include <iterator>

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
  if (auto session = state_->session.lock()) session->cancel(state_->id);
}

namespace {

json media_ref(const json& value) {
  if (value.is_string()) return json{{"path", value}};
  if (value.is_array()) {
    json refs = json::array();
    for (const auto& v : value) refs.push_back(media_ref(v));
    return refs;
  }
  if (value.is_object() && value.contains("frames")) {
    json video = value;
    video["frames"] = media_ref(value["frames"]);
    if (value.contains("audio") && !value["audio"].is_null()) video["audio"] = media_ref(value["audio"]);
    return video;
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

}  // namespace

GGen GGen::open(Options options) {
  bool relay = options.url.has_value();
  std::vector<std::string> misplaced;
  if (relay) {
    if (!options.model_dirs.empty()) misplaced.push_back("model_dirs");
    if (!options.backend.empty()) misplaced.push_back("backend");
    if (options.device) misplaced.push_back("device");
    if (options.hf_token) misplaced.push_back("hf_token");
    if (options.civitai_token) misplaced.push_back("civitai_token");
    if (!options.engine.empty()) misplaced.push_back("engine");
  } else if (options.api_key) {
    misplaced.push_back("api_key");
  }
  if (!misplaced.empty()) {
    std::string names;
    for (const auto& name : misplaced) names += (names.empty() ? "" : ", ") + name;
    throw GGenError("INPUT_INVALID", names + ": only " + (relay ? "without" : "with") + " url", misplaced[0]);
  }

  auto resolved = resolve_binary(options, relay ? detail::relay_backend() : options.backend);
  std::vector<std::string> args;
  detail::Env env;
  if (relay) {
    args.insert(args.end(), {"--url", *options.url});
    api_key_env(options.api_key, env);
  } else {
    args = local_args(options, resolved.backend, env);
  }
  return GGen(detail::Session::start(resolved.path, args, env, options.stop_token));
}

GGenServer GGen::serve(ServeOptions options) {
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

Result GGen::generate(std::string_view kind, GenerateOptions options) {
  session_->check_waiting();
  return submit(kind, std::move(options)).result();
}

Job GGen::submit(std::string_view kind, GenerateOptions options) {
  json request{{"kind", kind},
               {"inputs", media_refs(kind, options.inputs)},
               {"params", options.params.is_null() ? json::object() : options.params}};
  if (!options.components.is_null()) request["components"] = options.components;
  if (!options.formats.is_null()) request["formats"] = options.formats;
  return run(std::move(request), std::move(options.id), std::move(options.on_progress), std::move(options.on_log),
             options.stop_token);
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
  return run(std::move(request), std::move(options.id), std::move(options.on_progress), std::move(options.on_log),
             options.stop_token);
}

Job GGen::run(json request, std::string id, std::function<void(const Progress&)> on_progress,
              std::function<void(const LogRecord&)> on_log, std::stop_token stop_token) {
  if (id.empty()) id = detail::random_uuid();
  std::weak_ptr<detail::Session> weak = session_;
  auto convert = [weak](const json& message) {
    auto session = weak.lock();
    if (!session) throw GGenError("PROCESS_EXITED", "the session is gone");
    std::map<std::string, Output, std::less<>> outputs;
    if (message.contains("outputs") && message["outputs"].is_array()) {
      for (const auto& output : message["outputs"]) {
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

}  // namespace ggen
