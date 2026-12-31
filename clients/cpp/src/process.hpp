#pragma once

#include <cstddef>
#include <cstdint>
#include <filesystem>
#include <memory>
#include <mutex>
#include <optional>
#include <stop_token>
#include <string>
#include <string_view>
#include <thread>
#include <utility>
#include <vector>

#include "ggen/ggen.hpp"

namespace ggen::detail {

// The bytes of a child's stderr kept for an error.
inline constexpr std::size_t STDERR_TAIL = 16 * 1024;

// Variables set in the child on top of the caller's environment.
using Env = std::vector<std::pair<std::string, std::string>>;

struct ExitStatus {
  int code = -1;
  int signal = 0;

  bool success() const { return signal == 0 && code == 0; }
  // " with 1" or " with SIGKILL".
  std::string describe() const;
};

// A child process with pipes for stdout and stderr, and for stdin unless it reads the null device.
class Child {
 public:
  // Starts `program`, looked up in PATH when `search` is set. Throws `std::system_error`.
  static std::unique_ptr<Child> spawn(const std::filesystem::path& program, const std::vector<std::string>& args,
                                      const Env& env, bool pipe_stdin, bool search = false);

  Child(const Child&) = delete;
  Child& operator=(const Child&) = delete;
  // Closes the pipes left open; does not wait.
  ~Child();

  std::int64_t pid() const;
  // Blocks until data or the end; 0 at the end. Each pipe is read by one thread at a time.
  std::size_t read_stdout(char* buffer, std::size_t size);
  std::size_t read_stderr(char* buffer, std::size_t size);
  // False once the child closed its stdin.
  bool write_stdin(std::string_view data);
  void close_stdin();
  // Closes stdout and stderr once nothing reads them.
  void close_output();
  void kill();
  // Waits for the child to exit; later calls return the same status.
  ExitStatus wait();

  struct Impl;

 private:
  explicit Child(std::unique_ptr<Impl> impl);
  std::unique_ptr<Impl> impl_;
};

// The last `STDERR_TAIL` bytes of `text`.
std::string stderr_end(std::string text);

// `PROCESS_EXITED` of `command`, which ended with `status`, with the end of its stderr.
GGenError exit_error(const std::string& command, const ExitStatus& status, std::string process_stderr);

// A `ggen` process that lives until its stdin ends, and the end of its stderr.
class Daemon {
 public:
  // Runs `binary command args...`. Throws `PROCESS_EXITED` when it does not start.
  Daemon(std::filesystem::path binary, const std::string& command, const std::vector<std::string>& args,
         const Env& env);
  ~Daemon();

  Child& child() const { return *child_; }
  std::string stderr_tail() const;
  // Waits for the exit and the end of stderr; called by one thread at a time.
  ExitStatus wait();
  GGenError exit_error(const ExitStatus& status) const;

 private:
  struct Tail {
    std::mutex lock;
    std::string text;
  };

  std::filesystem::path binary_;
  std::shared_ptr<Child> child_;
  std::shared_ptr<Tail> tail_;
  std::thread errors_;
};

struct Captured {
  ExitStatus status;
  std::string out;
  std::string err;
};

// Runs `program` with the null device as stdin and returns its output.
Captured capture(const std::filesystem::path& program, const std::vector<std::string>& args, std::stop_token stop = {},
                 const Env& env = {});

std::string to_utf8(const std::filesystem::path& path);
std::filesystem::path from_utf8(std::string_view text);

bool is_windows();

// The device and file number of `path`, unless it is absent.
std::optional<std::pair<std::uint64_t, std::uint64_t>> file_identity(const std::filesystem::path& path);

}  // namespace ggen::detail
