#pragma once

#include <condition_variable>
#include <deque>
#include <filesystem>
#include <future>
#include <map>
#include <memory>
#include <mutex>
#include <optional>
#include <string>
#include <thread>
#include <unordered_map>

#include "ggen/ggen.hpp"
#include "process.hpp"

namespace ggen::detail {

// The default `--max-job-bytes` of `ggen session`.
inline constexpr std::size_t MAX_LINE_BYTES = 16 << 20;
// The nesting `ggen session` parses.
inline constexpr int MAX_DEPTH = 127;

// Where `save` moved each session file, and which file each saved path holds, so a resubmitted
// job's outputs point to it.
class Moves {
 public:
  std::filesystem::path path_of(const std::string& origin, const std::string& name);
  std::filesystem::path save(const std::string& origin, const std::string& name, const std::filesystem::path& path);

 private:
  struct Moved {
    std::filesystem::path target;
    std::pair<std::uint64_t, std::uint64_t> identity;
  };

  std::mutex gate_;
  std::mutex saving_;
  std::map<std::string, Moved> targets_;
  std::map<std::string, std::string> owners_;
};

struct CancelOnStop {
  std::weak_ptr<JobState> job;
  void operator()() const noexcept;
};

struct JobState : std::enable_shared_from_this<JobState> {
  std::string id;
  std::weak_ptr<Session> session;
  std::function<void(const Progress&)> on_progress;
  std::function<void(const LogRecord&)> on_log;
  std::function<void(const std::shared_ptr<JobState>&)> on_done;
  std::function<Result(const json&)> convert;
  // Read and written on the thread that reads the session.
  std::exception_ptr failure;

  std::mutex lock;
  std::condition_variable settled;
  bool done = false;
  std::optional<Result> value;
  std::exception_ptr error;
  std::optional<std::stop_callback<CancelOnStop>> stop;

  void succeed(const json& message);
  void reject(std::exception_ptr error);

 private:
  void finish(std::optional<Result> result, std::exception_ptr thrown);
};

// One `ggen session` process and the JSON lines exchanged with it.
class Session : public std::enable_shared_from_this<Session> {
 public:
  // With `provisions`, the session starts a remote instance, and a stop request or a failed start closes its stdin
  // so that it stops the instance.
  static std::shared_ptr<Session> start(const std::filesystem::path& binary, const std::vector<std::string>& args,
                                        const Env& env, std::stop_token stop, bool provisions = false,
                                        std::function<void(const Provision&)> on_provision = {});
  ~Session();

  std::shared_ptr<JobState> submit(const std::string& id, const json& request,
                                   std::function<void(const Progress&)> on_progress,
                                   std::function<void(const LogRecord&)> on_log,
                                   std::function<void(const std::shared_ptr<JobState>&)> on_done,
                                   std::function<Result(const json&)> convert, std::stop_token stop);
  // Cancels `job` unless it has ended, so that a later job of its ID is not cancelled.
  void cancel(const std::shared_ptr<JobState>& job);
  json health();
  // Stops the jobs left and waits for the process to exit.
  void close();
  // Closes the process's stdin without waiting; for a destructor that runs where it cannot wait.
  void abandon();
  bool closed();
  bool has_exited();
  // Refuses to wait in a progress or log callback.
  void check_waiting() const;
  bool on_reader_thread() const;

  const std::string& backend() const { return backend_; }
  std::int64_t pid() const { return daemon_.child().pid(); }
  Output to_output(const json& output) const;

 private:
  Session(const std::filesystem::path& binary, const std::vector<std::string>& args, const Env& env);
  void begin();
  void send(std::optional<std::string> line);
  void check_open();
  void read_events();
  void write_lines();
  void handle(const std::string& line);
  void dispatch(const json& message);
  void refuse(const json& message, const json::exception& error);
  void receive(const json& message);
  void exited();
  void settle(const std::string& id);

  Daemon daemon_;
  std::shared_ptr<Moves> moves_;
  std::string backend_;

  std::mutex lock_;
  std::mutex close_lock_;
  std::unordered_map<std::string, std::shared_ptr<JobState>> pending_;
  std::unordered_map<std::string, std::shared_ptr<std::promise<json>>> queries_;
  bool closing_ = false;
  bool closed_ = false;
  std::exception_ptr exit_error_;

  bool ready_ = false;
  std::function<void(const Provision&)> on_provision_;
  std::promise<void> started_;
  bool started_set_ = false;

  // A line to write, or the job to cancel when the writer reaches it; none ends stdin.
  struct Outgoing {
    std::optional<std::string> line;
    std::optional<std::pair<std::string, std::weak_ptr<JobState>>> cancel;
  };

  std::mutex outbox_lock_;
  std::condition_variable outbox_ready_;
  std::deque<Outgoing> outbox_;

  std::thread reader_;
  std::thread writer_;
  std::thread::id reader_id_;
};

template <typename T>
std::optional<T> optional_of(const json& object, const char* key) {
  if (!object.contains(key) || object[key].is_null()) return std::nullopt;
  return object[key].get<T>();
}

// Reads what the event `output` has by its type.
void read_contents(const json& output, OutputContents& contents);

// The JSON in the file of `contents`, which is an `Output`; throws `<name> is <refusal>` unless it is of `type`.
json read_output(const OutputContents& contents, std::string_view type, const char* refusal);

GGenError error_of(const json& detail, std::vector<LogRecord> log = {}, std::string process_stderr = {});

// The input keys of `kind` that hold files.
const std::vector<std::string>* media_inputs(std::string_view kind);

}  // namespace ggen::detail
