#include <fcntl.h>
#include <pthread.h>
#include <signal.h>
#include <spawn.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <unistd.h>

#include <algorithm>
#include <cerrno>
#include <cstring>
#include <mutex>
#include <system_error>
#include <utility>

#include "process.hpp"

extern char** environ;

namespace ggen::detail {

namespace {

// Held while pipes are made and a child spawned, so no child of this library inherits another's
// pipe between `pipe` and `FD_CLOEXEC` on systems without `pipe2`.
std::mutex spawning;

void close_fd(int& fd) {
  if (fd >= 0) {
    ::close(fd);
    fd = -1;
  }
}

void make_pipe(int fds[2]) {
#if defined(__linux__)
  if (::pipe2(fds, O_CLOEXEC) != 0) throw std::system_error(errno, std::generic_category(), "pipe");
#else
  if (::pipe(fds) != 0) throw std::system_error(errno, std::generic_category(), "pipe");
  ::fcntl(fds[0], F_SETFD, FD_CLOEXEC);
  ::fcntl(fds[1], F_SETFD, FD_CLOEXEC);
#endif
}

std::size_t read_fd(int fd, char* buffer, std::size_t size) {
  for (;;) {
    auto n = ::read(fd, buffer, size);
    if (n >= 0) return static_cast<std::size_t>(n);
    if (errno != EINTR) return 0;
  }
}

}  // namespace

std::string ExitStatus::describe() const {
  if (signal == 0) return " with " + std::to_string(code);
  for (auto [number, name] :
       {std::pair{SIGKILL, "SIGKILL"}, std::pair{SIGTERM, "SIGTERM"}, std::pair{SIGSEGV, "SIGSEGV"},
        std::pair{SIGABRT, "SIGABRT"}, std::pair{SIGBUS, "SIGBUS"}, std::pair{SIGILL, "SIGILL"},
        std::pair{SIGINT, "SIGINT"}, std::pair{SIGPIPE, "SIGPIPE"}}) {
    if (number == signal) return std::string(" with ") + name;
  }
  return " with signal " + std::to_string(signal);
}

struct Child::Impl {
  pid_t pid = -1;
  int in = -1;
  int out = -1;
  int err = -1;
  std::mutex lock;
  std::mutex waiting;
  bool reaped = false;
  ExitStatus status;

  Impl();
  ~Impl();
};

namespace {

// The children whose pipes a forked process closes, so that a fork without exec does not keep a
// session's stdin open.
std::mutex live_lock;
std::vector<Child::Impl*> live;

void lock_live() { live_lock.lock(); }
void unlock_live() { live_lock.unlock(); }

void close_in_fork() {
  for (auto* impl : live) {
    close_fd(impl->in);
    close_fd(impl->out);
    close_fd(impl->err);
  }
  live.clear();
  live_lock.unlock();
}

}  // namespace

Child::Impl::Impl() {
  static std::once_flag registered;
  std::call_once(registered, [] { ::pthread_atfork(lock_live, unlock_live, close_in_fork); });
  std::lock_guard guard(live_lock);
  live.push_back(this);
}

Child::Impl::~Impl() {
  {
    std::lock_guard guard(live_lock);
    live.erase(std::find(live.begin(), live.end(), this));
  }
  close_fd(in);
  close_fd(out);
  close_fd(err);
}

Child::Child(std::unique_ptr<Impl> impl) : impl_(std::move(impl)) {}

Child::~Child() = default;

std::unique_ptr<Child> Child::spawn(const std::filesystem::path& program, const std::vector<std::string>& args,
                                    const Env& env, bool pipe_stdin, bool search) {
  std::vector<std::string> variables;
  for (char** e = environ; e && *e; ++e) {
    std::string_view entry(*e);
    auto name = entry.substr(0, entry.find('='));
    bool replaced = name == "GGEN_API_KEY";
    for (const auto& [key, value] : env) replaced = replaced || key == name;
    if (!replaced) variables.emplace_back(entry);
  }
  for (const auto& [key, value] : env) variables.push_back(key + "=" + value);
  std::vector<char*> envp;
  for (auto& v : variables) envp.push_back(v.data());
  envp.push_back(nullptr);

  std::string path = program.string();
  std::vector<std::string> argv_storage{path};
  argv_storage.insert(argv_storage.end(), args.begin(), args.end());
  std::vector<char*> argv;
  for (auto& a : argv_storage) argv.push_back(a.data());
  argv.push_back(nullptr);

  auto impl = std::make_unique<Impl>();
  std::lock_guard guard(spawning);
  int in[2] = {-1, -1};
  int out[2] = {-1, -1};
  int err[2] = {-1, -1};
  auto close_all = [&] {
    for (int* p : {in, out, err}) {
      close_fd(p[0]);
      close_fd(p[1]);
    }
  };
  try {
    if (pipe_stdin) {
      make_pipe(in);
#if defined(__APPLE__)
      // Only this end: the child shares the flags of the ends it inherits.
      if (::fcntl(in[1], F_SETNOSIGPIPE, 1) != 0) {
        throw std::system_error(errno, std::generic_category(), "F_SETNOSIGPIPE");
      }
#endif
    }
    make_pipe(out);
    make_pipe(err);
  } catch (...) {
    close_all();
    throw;
  }

  posix_spawn_file_actions_t actions;
  posix_spawn_file_actions_init(&actions);
  if (pipe_stdin) {
    posix_spawn_file_actions_adddup2(&actions, in[0], 0);
  } else {
    posix_spawn_file_actions_addopen(&actions, 0, "/dev/null", O_RDONLY, 0);
  }
  posix_spawn_file_actions_adddup2(&actions, out[1], 1);
  posix_spawn_file_actions_adddup2(&actions, err[1], 2);

  posix_spawnattr_t attributes;
  posix_spawnattr_init(&attributes);
  sigset_t defaults;
  sigemptyset(&defaults);
  sigaddset(&defaults, SIGPIPE);
  sigset_t none;
  sigemptyset(&none);
  posix_spawnattr_setsigdefault(&attributes, &defaults);
  posix_spawnattr_setsigmask(&attributes, &none);
  posix_spawnattr_setflags(&attributes, POSIX_SPAWN_SETSIGDEF | POSIX_SPAWN_SETSIGMASK);

  pid_t pid = -1;
  int failed = search ? ::posix_spawnp(&pid, path.c_str(), &actions, &attributes, argv.data(), envp.data())
                      : ::posix_spawn(&pid, path.c_str(), &actions, &attributes, argv.data(), envp.data());
  posix_spawn_file_actions_destroy(&actions);
  posix_spawnattr_destroy(&attributes);
  close_fd(in[0]);
  close_fd(out[1]);
  close_fd(err[1]);
  if (failed != 0) {
    close_all();
    throw std::system_error(failed, std::generic_category(), path);
  }
  impl->pid = pid;
  impl->in = in[1];
  impl->out = out[0];
  impl->err = err[0];
  return std::unique_ptr<Child>(new Child(std::move(impl)));
}

std::int64_t Child::pid() const { return impl_->pid; }

std::size_t Child::read_stdout(char* buffer, std::size_t size) { return read_fd(impl_->out, buffer, size); }

std::size_t Child::read_stderr(char* buffer, std::size_t size) { return read_fd(impl_->err, buffer, size); }

bool Child::write_stdin(std::string_view data) {
  if (impl_->in < 0) return false;
#if defined(__linux__)
  // A write to a closed pipe raises SIGPIPE on the writing thread; it stays blocked and pending
  // there instead of ending the process. macOS raises it on the process, so `spawn` turns it off.
  sigset_t pipe_signal;
  sigset_t previous;
  sigemptyset(&pipe_signal);
  sigaddset(&pipe_signal, SIGPIPE);
  pthread_sigmask(SIG_BLOCK, &pipe_signal, &previous);
#endif
  bool written = true;
  while (!data.empty()) {
    auto n = ::write(impl_->in, data.data(), data.size());
    if (n < 0) {
      if (errno == EINTR) continue;
      written = false;
      break;
    }
    data.remove_prefix(static_cast<std::size_t>(n));
  }
#if defined(__linux__)
  if (!written) {
    timespec zero{};
    while (sigtimedwait(&pipe_signal, nullptr, &zero) > 0) {
    }
  }
  pthread_sigmask(SIG_SETMASK, &previous, nullptr);
#endif
  return written;
}

void Child::close_stdin() {
  std::lock_guard guard(live_lock);
  close_fd(impl_->in);
}

void Child::close_output() {
  std::lock_guard guard(live_lock);
  close_fd(impl_->out);
  close_fd(impl_->err);
}

void Child::kill() {
  std::lock_guard guard(impl_->lock);
  if (!impl_->reaped) ::kill(impl_->pid, SIGKILL);
}

ExitStatus Child::wait() {
  std::lock_guard waiting(impl_->waiting);
  {
    std::lock_guard guard(impl_->lock);
    if (impl_->reaped) return impl_->status;
  }
  siginfo_t info{};
  while (::waitid(P_PID, static_cast<id_t>(impl_->pid), &info, WEXITED | WNOWAIT) != 0 && errno == EINTR) {
  }
  std::lock_guard guard(impl_->lock);
  int raw = 0;
  while (::waitpid(impl_->pid, &raw, 0) < 0 && errno == EINTR) {
  }
  impl_->reaped = true;
  if (WIFSIGNALED(raw)) {
    impl_->status.signal = WTERMSIG(raw);
  } else if (WIFEXITED(raw)) {
    impl_->status.code = WEXITSTATUS(raw);
  }
  return impl_->status;
}

std::string to_utf8(const std::filesystem::path& path) { return path.string(); }

std::filesystem::path from_utf8(std::string_view text) { return std::filesystem::path(text); }

bool is_windows() { return false; }

std::optional<std::pair<std::uint64_t, std::uint64_t>> file_identity(const std::filesystem::path& path) {
  struct stat info{};
  if (::stat(path.c_str(), &info) != 0) return std::nullopt;
  return std::pair{static_cast<std::uint64_t>(info.st_dev), static_cast<std::uint64_t>(info.st_ino)};
}

}  // namespace ggen::detail
