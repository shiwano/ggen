#include "process.hpp"

#include <thread>

namespace ggen::detail {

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
