#pragma once

#include <cstddef>
#include <cstdint>
#include <filesystem>
#include <memory>
#include <optional>
#include <stop_token>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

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
