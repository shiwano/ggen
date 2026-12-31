#include "process.hpp"

#include <system_error>

namespace ggen::detail {

std::string stderr_end(std::string text) {
  if (text.size() > STDERR_TAIL) text.erase(0, text.size() - STDERR_TAIL);
  return text;
}

GGenError exit_error(const std::string& command, const ExitStatus& status, std::string process_stderr) {
  return GGenError("PROCESS_EXITED", command + " exited" + status.describe(), std::nullopt, {},
                   stderr_end(std::move(process_stderr)));
}

Daemon::Daemon(std::filesystem::path binary, const std::string& command, const std::vector<std::string>& args,
               const Env& env)
    : binary_(std::move(binary)), tail_(std::make_shared<Tail>()) {
  std::vector<std::string> arguments{command};
  arguments.insert(arguments.end(), args.begin(), args.end());
  try {
    child_ = Child::spawn(binary_, arguments, env, true);
  } catch (const std::system_error& e) {
    throw GGenError("PROCESS_EXITED", to_utf8(binary_) + ": " + e.what());
  }
  try {
    errors_ = std::thread([child = child_, tail = tail_] {
      char buffer[4096];
      while (auto n = child->read_stderr(buffer, sizeof buffer)) {
        std::lock_guard guard(tail->lock);
        tail->text = stderr_end(std::move(tail->text.append(buffer, n)));
      }
    });
  } catch (...) {
    child_->kill();
    child_->wait();
    throw;
  }
}

Daemon::~Daemon() {
  if (errors_.joinable()) errors_.detach();
}

std::string Daemon::stderr_tail() const {
  std::lock_guard guard(tail_->lock);
  return tail_->text;
}

ExitStatus Daemon::wait() {
  auto status = child_->wait();
  if (errors_.joinable()) errors_.join();
  return status;
}

GGenError Daemon::exit_error(const ExitStatus& status) const {
  return detail::exit_error(to_utf8(binary_), status, stderr_tail());
}

Captured capture(const std::filesystem::path& program, const std::vector<std::string>& args, std::stop_token stop,
                 const Env& env) {
  auto child = Child::spawn(program, args, env, false);
  std::stop_callback on_stop(stop, [&] { child->kill(); });
  Captured captured;
  std::thread errors([&] {
    char buffer[4096];
    while (auto n = child->read_stderr(buffer, sizeof buffer)) captured.err.append(buffer, n);
  });
  char buffer[65536];
  while (auto n = child->read_stdout(buffer, sizeof buffer)) captured.out.append(buffer, n);
  errors.join();
  captured.status = child->wait();
  return captured;
}

}  // namespace ggen::detail
