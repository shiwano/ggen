#include "session.hpp"

#include <algorithm>
#include <cmath>

#include "util.hpp"

namespace fs = std::filesystem;

namespace ggen::detail {

GGenError error_of(const json& detail, std::vector<LogRecord> log, std::string process_stderr) {
  if (!detail.is_object()) {
    return GGenError("INTERNAL", "an error event without an error", std::nullopt, std::move(log),
                     std::move(process_stderr));
  }
  std::optional<std::string> field;
  if (detail.contains("field") && detail["field"].is_string()) field = detail["field"].get<std::string>();
  auto text = [&](const char* key) {
    return detail.contains(key) && detail[key].is_string() ? detail[key].get<std::string>() : std::string();
  };
  return GGenError(text("code"), text("message"), std::move(field), std::move(log), std::move(process_stderr));
}

namespace {

std::exception_ptr failure_of(const json& detail, std::vector<LogRecord> log = {}, std::string process_stderr = {}) {
  return std::make_exception_ptr(error_of(detail, std::move(log), std::move(process_stderr)));
}

GGenError unreadable(const json::exception& thrown) {
  return GGenError("INTERNAL", std::string("an unreadable event: ") + thrown.what());
}

LogRecord log_record(const json& record) {
  return LogRecord{record.value("level", std::string()), record.value("message", std::string())};
}

template <typename T>
std::optional<T> optional_of(const json& object, const char* key) {
  if (!object.contains(key) || object[key].is_null()) return std::nullopt;
  return object[key].get<T>();
}

std::string path_key(const fs::path& path) {
  auto key = to_utf8(path);
  if (is_windows()) {
    for (auto& c : key) c = static_cast<char>(std::tolower(static_cast<unsigned char>(c)));
  }
  return key;
}

fs::filesystem_error overwritten(const fs::path& target, const std::string& name) {
  return fs::filesystem_error(to_utf8(target) + " no longer holds " + name + "; it was overwritten", target,
                              std::make_error_code(std::errc::no_such_file_or_directory));
}

}  // namespace

fs::path Moves::path_of(const std::string& origin, const std::string& name) {
  Moved moved;
  {
    std::lock_guard guard(gate_);
    auto found = targets_.find(origin);
    if (found == targets_.end()) return from_utf8(origin);
    moved = found->second;
    auto owner = owners_.find(path_key(moved.target));
    if (owner == owners_.end() || owner->second != origin) throw overwritten(moved.target, name);
  }
  auto now = file_identity(moved.target);
  if (now && *now != moved.identity) throw overwritten(moved.target, name);
  return moved.target;
}

fs::path Moves::save(const std::string& origin, const std::string& name, const fs::path& path) {
  std::lock_guard saving(saving_);
  auto target = fs::absolute(path).lexically_normal();
  auto source = path_of(origin, name);
  if (path_key(source) == path_key(target)) return target;
  auto dir = target.parent_path();
  fs::create_directories(dir);
  auto temp = dir / from_utf8("." + to_utf8(target.filename()) + "." + random_uuid() + ".tmp");
  std::error_code error;
  bool copied = false;
  fs::rename(source, temp, error);
  if (error) {
    if (error != std::errc::cross_device_link) throw fs::filesystem_error("cannot move", source, temp, error);
    try {
      fs::copy_file(source, temp);
    } catch (...) {
      std::error_code ignored;
      fs::remove(temp, ignored);
      throw;
    }
    copied = true;
  }
  fs::rename(temp, target, error);
  if (error) {
    std::error_code ignored;
    if (copied) {
      fs::remove(temp, ignored);
    } else {
      fs::rename(temp, source, ignored);
    }
    throw fs::filesystem_error("cannot move", temp, target, error);
  }
  if (copied) {
    std::error_code ignored;
    fs::remove(source, ignored);
  }
  auto identity = file_identity(target);
  if (!identity) {
    throw fs::filesystem_error(to_utf8(target) + " vanished after the move", target,
                               std::make_error_code(std::errc::no_such_file_or_directory));
  }
  std::lock_guard guard(gate_);
  targets_[origin] = Moved{target, *identity};
  owners_[path_key(target)] = origin;
  return target;
}

void CancelOnStop::operator()() const noexcept {
  if (auto state = job.lock()) {
    {
      std::lock_guard guard(state->lock);
      if (state->done) return;
    }
    if (auto session = state->session.lock()) session->cancel(state);
  }
}

void JobState::succeed(const json& message) {
  std::optional<Result> result;
  try {
    result = convert(message);
  } catch (const json::exception& e) {
    reject(std::make_exception_ptr(unreadable(e)));
    return;
  } catch (...) {
    reject(std::current_exception());
    return;
  }
  std::lock_guard guard(lock);
  if (done) return;
  value = std::move(result);
  done = true;
  settled.notify_all();
}

void JobState::reject(std::exception_ptr thrown) {
  std::lock_guard guard(lock);
  if (done) return;
  error = std::move(thrown);
  done = true;
  settled.notify_all();
}

Session::Session(fs::path binary, std::unique_ptr<Child> child)
    : binary_(std::move(binary)), child_(std::move(child)), moves_(std::make_shared<Moves>()) {}

Session::~Session() {
  for (auto* thread : {&reader_, &writer_, &errors_}) {
    if (thread->joinable()) thread->detach();
  }
}

std::shared_ptr<Session> Session::start(const fs::path& binary, const std::vector<std::string>& args, const Env& env,
                                        std::stop_token stop, bool provisions,
                                        std::function<void(const Provision&)> on_provision) {
  std::vector<std::string> arguments{"session"};
  arguments.insert(arguments.end(), args.begin(), args.end());
  std::unique_ptr<Child> child;
  try {
    child = Child::spawn(binary, arguments, env, true);
  } catch (const std::system_error& e) {
    throw GGenError("PROCESS_EXITED", to_utf8(binary) + ": " + e.what());
  }
  std::shared_ptr<Session> session(new Session(binary, std::move(child)));
  session->on_provision_ = std::move(on_provision);
  session->begin();
  auto started = session->started_.get_future();
  auto end = [&] {
    if (provisions) {
      session->send(std::nullopt);
    } else {
      session->child_->kill();
    }
  };
  {
    std::stop_callback on_stop(stop, end);
    started.wait();
  }
  try {
    if (stop.stop_requested()) throw GGenError("CANCELLED", "the start was stopped");
    started.get();
  } catch (...) {
    end();
    session->close();
    throw;
  }
  return session;
}

void Session::begin() {
  auto self = shared_from_this();
  errors_ = std::thread([self] { self->read_stderr(); });
  writer_ = std::thread([self] { self->write_lines(); });
  reader_ = std::thread([self] { self->read_events(); });
  reader_id_ = reader_.get_id();
}

bool Session::on_reader_thread() const { return std::this_thread::get_id() == reader_id_; }

void Session::check_waiting() const {
  if (on_reader_thread()) {
    throw std::logic_error("a progress or log callback cannot wait for a job or the session");
  }
}

std::string Session::stderr_tail() {
  std::lock_guard guard(lock_);
  return stderr_;
}

void Session::check_open() {
  if (exit_error_) std::rethrow_exception(exit_error_);
  if (closing_) throw GGenError("PROCESS_EXITED", "the session is closed");
}

void Session::send(std::optional<std::string> line) {
  {
    std::lock_guard guard(outbox_lock_);
    outbox_.push_back(Outgoing{std::move(line), {}});
  }
  outbox_ready_.notify_one();
}

std::shared_ptr<JobState> Session::submit(const std::string& id, const json& request,
                                          std::function<void(const Progress&)> on_progress,
                                          std::function<void(const LogRecord&)> on_log,
                                          std::function<Result(const json&)> convert, std::stop_token stop) {
  json message{{"type", "submit"}, {"id", id}, {"request", request}};
  std::function<int(const json&)> depth = [&](const json& value) {
    if (value.is_number_float() && !std::isfinite(value.get<double>())) {
      throw GGenError("INPUT_INVALID", "the request holds a number that is not finite");
    }
    if (!value.is_structured()) return 0;
    int deepest = 0;
    for (const auto& child : value) deepest = std::max(deepest, depth(child));
    return deepest + 1;
  };
  if (depth(message) > MAX_DEPTH) {
    throw GGenError("INPUT_INVALID", "the request nests deeper than " + std::to_string(MAX_DEPTH) + " levels");
  }
  std::string line;
  try {
    json{{"id", id}}.dump();
  } catch (const json::type_error&) {
    throw GGenError("INPUT_INVALID", "id: not UTF-8", "id");
  }
  try {
    line = message.dump();
  } catch (const json::type_error& e) {
    throw GGenError("INPUT_INVALID", std::string("the request is not UTF-8: ") + e.what());
  }
  if (line.size() + 1 > MAX_LINE_BYTES) {
    throw GGenError("PAYLOAD_TOO_LARGE", "the request exceeds " + std::to_string(MAX_LINE_BYTES) + " bytes");
  }
  if (stop.stop_requested()) throw GGenError("CANCELLED", "job " + id + " was cancelled");
  auto job = std::make_shared<JobState>();
  job->id = id;
  job->session = weak_from_this();
  job->on_progress = std::move(on_progress);
  job->on_log = std::move(on_log);
  job->convert = std::move(convert);
  {
    std::lock_guard guard(lock_);
    check_open();
    if (pending_.contains(id)) throw GGenError("JOB_CONFLICT", "job " + id + " is already running");
    pending_[id] = job;
  }
  send(line + "\n");
  job->stop.emplace(stop, CancelOnStop{job});
  return job;
}

void Session::cancel(const std::shared_ptr<JobState>& job) {
  {
    std::lock_guard guard(lock_);
    if (closed_) return;
  }
  {
    std::lock_guard guard(outbox_lock_);
    outbox_.push_back(Outgoing{std::nullopt, std::pair{job->id, std::weak_ptr{job}}});
  }
  outbox_ready_.notify_one();
}

json Session::health() {
  check_waiting();
  auto id = random_uuid();
  auto answer = std::make_shared<std::promise<json>>();
  auto future = answer->get_future();
  {
    std::lock_guard guard(lock_);
    check_open();
    queries_[id] = answer;
  }
  send(json{{"type", "health"}, {"id", id}}.dump() + "\n");
  return future.get();
}

void Session::close() {
  check_waiting();
  std::lock_guard close_guard(close_lock_);
  {
    std::lock_guard guard(lock_);
    if (closed_) return;
    closing_ = true;
  }
  send(std::nullopt);
  for (auto* thread : {&reader_, &writer_, &errors_}) {
    if (thread->joinable()) thread->join();
  }
  child_->close_output();
  std::lock_guard guard(lock_);
  closed_ = true;
}

void Session::abandon() {
  {
    std::lock_guard guard(lock_);
    closing_ = true;
  }
  send(std::nullopt);
}

bool Session::closed() {
  std::lock_guard guard(lock_);
  return closed_;
}

bool Session::has_exited() {
  std::lock_guard guard(lock_);
  return exit_error_ != nullptr;
}

void Session::read_stderr() {
  char buffer[4096];
  while (auto n = child_->read_stderr(buffer, sizeof buffer)) {
    std::lock_guard guard(lock_);
    stderr_.append(buffer, n);
    if (stderr_.size() > STDERR_TAIL) stderr_.erase(0, stderr_.size() - STDERR_TAIL);
  }
}

void Session::write_lines() {
  bool broken = false;
  for (;;) {
    Outgoing next;
    {
      std::unique_lock guard(outbox_lock_);
      outbox_ready_.wait(guard, [&] { return !outbox_.empty(); });
      next = std::move(outbox_.front());
      outbox_.pop_front();
    }
    auto& line = next.line;
    if (next.cancel) {
      const auto& [id, job] = *next.cancel;
      std::lock_guard guard(lock_);
      auto running = pending_.find(id);
      if (running == pending_.end() || running->second.owner_before(job) || job.owner_before(running->second)) {
        continue;
      }
      line = json{{"type", "cancel"}, {"id", id}}.dump() + "\n";
    }
    if (!line) break;
    if (!broken && !child_->write_stdin(*line)) broken = true;
  }
  child_->close_stdin();
}

void Session::read_events() {
  std::string pending;
  std::string buffer(1 << 16, '\0');
  while (auto n = child_->read_stdout(buffer.data(), buffer.size())) {
    pending.append(buffer.data(), n);
    std::size_t start = 0;
    for (auto end = pending.find('\n'); end != std::string::npos; end = pending.find('\n', start)) {
      handle(pending.substr(start, end - start));
      start = end + 1;
    }
    pending.erase(0, start);
  }
  exited();
}

void Session::handle(const std::string& line) {
  auto message = json::parse(line, nullptr, false);
  if (message.is_discarded() || !message.is_object()) return;
  try {
    dispatch(message);
  } catch (const json::exception& e) {
    refuse(message, e);
  }
}

void Session::refuse(const json& message, const json::exception& thrown) {
  auto error = std::make_exception_ptr(unreadable(thrown));
  if (!started_set_) {
    started_set_ = true;
    started_.set_exception(error);
    return;
  }
  if (!message.contains("id") || !message["id"].is_string()) return;
  auto id = message["id"].get<std::string>();
  auto type = message.contains("type") && message["type"].is_string() ? message["type"].get<std::string>() : "";
  bool terminal = type == "succeeded" || type == "failed" || type == "cancelled" || type == "error";
  std::shared_ptr<std::promise<json>> answer;
  std::shared_ptr<JobState> job;
  {
    std::lock_guard guard(lock_);
    if (auto found = queries_.find(id); found != queries_.end()) {
      answer = found->second;
      queries_.erase(found);
    } else if (auto running = pending_.find(id); running != pending_.end()) {
      job = running->second;
      if (terminal) pending_.erase(running);
    }
  }
  if (answer) answer->set_exception(error);
  if (!job) return;
  if (!job->failure) {
    job->failure = error;
    if (!terminal) cancel(job);
  }
  job->reject(job->failure);
}

void Session::dispatch(const json& message) {
  auto type = message.value("type", std::string());
  if (ready_) {
    receive(message);
    return;
  }
  if (started_set_) return;
  if (type == "provision") {
    if (!on_provision_) return;
    Provision provision{message.value("name", std::string()), message.value("status", std::string()),
                        message.value("elapsedMs", std::int64_t{0})};
    try {
      on_provision_(provision);
    } catch (...) {
      started_set_ = true;
      started_.set_exception(std::current_exception());
      send(std::nullopt);
    }
  } else if (type == "ready") {
    if (message.contains("health") && message["health"].is_object()) {
      backend_ = message["health"].value("backend", std::string());
    }
    ready_ = true;
    started_set_ = true;
    started_.set_value();
  } else if (type == "error") {
    started_set_ = true;
    started_.set_exception(failure_of(message.value("error", json()), {}, stderr_tail()));
  }
}

void Session::exited() {
  auto status = child_->wait();
  if (errors_.joinable()) errors_.join();
  auto error = std::make_exception_ptr(
      GGenError("PROCESS_EXITED", to_utf8(binary_) + " exited" + status.describe(), std::nullopt, {}, stderr_tail()));
  std::unordered_map<std::string, std::shared_ptr<JobState>> jobs;
  std::unordered_map<std::string, std::shared_ptr<std::promise<json>>> queries;
  bool closing = false;
  {
    std::lock_guard guard(lock_);
    exit_error_ = error;
    jobs.swap(pending_);
    queries.swap(queries_);
    closing = closing_;
  }
  if (!started_set_) {
    started_set_ = true;
    started_.set_exception(error);
  }
  send(std::nullopt);
  for (auto& [id, job] : jobs) {
    job->reject(closing ? std::make_exception_ptr(GGenError("CANCELLED", "the session was closed")) : error);
  }
  for (auto& [id, answer] : queries) answer->set_exception(error);
}

void Session::settle(const std::string& id) {
  std::lock_guard guard(lock_);
  pending_.erase(id);
}

void Session::receive(const json& message) {
  if (!message.contains("id") || !message["id"].is_string()) return;
  auto id = message["id"].get<std::string>();
  auto type = message.value("type", std::string());
  if (type == "health" || type == "error") {
    std::shared_ptr<std::promise<json>> answer;
    {
      std::lock_guard guard(lock_);
      auto found = queries_.find(id);
      if (found != queries_.end()) {
        answer = found->second;
        queries_.erase(found);
      }
    }
    if (answer) {
      if (type == "health") {
        answer->set_value(message.value("health", json::object()));
      } else {
        answer->set_exception(failure_of(message.value("error", json())));
      }
      return;
    }
  }
  std::shared_ptr<JobState> job;
  {
    std::lock_guard guard(lock_);
    auto found = pending_.find(id);
    if (found == pending_.end()) return;
    job = found->second;
  }
  bool event = type == "status" || type == "log";
  if (job->failure) {
    if (event) return;
    settle(id);
    job->reject(job->failure);
    return;
  }
  if (event) {
    std::function<void()> callback;
    if (type == "status") {
      Progress progress{message.value("status", std::string()), optional_of<std::int64_t>(message, "queuePosition"),
                        optional_of<double>(message, "fraction")};
      if (job->on_progress) callback = [&job, progress = std::move(progress)] { job->on_progress(progress); };
    } else if (job->on_log) {
      callback = [&job, record = log_record(message.value("record", json::object()))] { job->on_log(record); };
    }
    if (!callback) return;
    try {
      callback();
    } catch (...) {
      job->failure = std::current_exception();
      cancel(job);
    }
    return;
  }
  if (type == "succeeded") {
    settle(id);
    job->succeed(message);
  } else if (type == "failed") {
    std::vector<LogRecord> log;
    if (message.contains("log") && message["log"].is_array()) {
      for (const auto& record : message["log"]) log.push_back(log_record(record));
    }
    settle(id);
    job->reject(failure_of(message.value("error", json()), std::move(log)));
  } else if (type == "cancelled") {
    settle(id);
    job->reject(std::make_exception_ptr(GGenError("CANCELLED", "job " + id + " was cancelled")));
  } else if (type == "error") {
    settle(id);
    job->reject(failure_of(message.value("error", json())));
  }
}

Output Session::to_output(const json& output) const {
  Output out;
  out.name = output.value("name", std::string());
  out.type = output.value("type", std::string());
  out.media_type = output.value("mediaType", std::string());
  out.size = output.value("size", std::int64_t{0});
  out.sha256 = output.value("sha256", std::string());
  out.width = optional_of<int>(output, "width");
  out.height = optional_of<int>(output, "height");
  out.fps = optional_of<double>(output, "fps");
  out.count = optional_of<int>(output, "count");
  out.sample_rate = optional_of<int>(output, "sampleRate");
  out.channels = optional_of<int>(output, "channels");
  out.dtype = optional_of<std::string>(output, "dtype");
  out.byte_order = optional_of<std::string>(output, "byteOrder");
  out.layout = optional_of<std::string>(output, "layout");
  if (output.contains("audio") && output["audio"].is_object()) {
    out.audio = AudioTrack{output["audio"].value("sampleRate", 0), output["audio"].value("channels", 0)};
  }
  out.moves_ = moves_;
  if (output.contains("file") && output["file"].is_string()) out.origin_ = output["file"].get<std::string>();
  if (output.contains("items") && output["items"].is_array()) {
    int index = 0;
    for (const auto& item : output["items"]) {
      Output image;
      image.name = out.name + "/" + std::to_string(index++);
      image.type = "image";
      image.media_type = out.media_type;
      image.size = item.value("size", std::int64_t{0});
      image.sha256 = item.value("sha256", std::string());
      image.width = out.width;
      image.height = out.height;
      image.origin_ = item.value("file", std::string());
      image.moves_ = moves_;
      out.items.push_back(std::move(image));
    }
  }
  return out;
}

}  // namespace ggen::detail
