#pragma once

#include <atomic>
#include <filesystem>
#include <memory>
#include <mutex>
#include <stop_token>
#include <string>
#include <thread>
#include <vector>

#include "ggen/ggen.hpp"
#include "process.hpp"

namespace ggen::detail {

// One `ggen serve --exit-on-stdin-eof` process.
class Server {
 public:
  // Starts the process and waits for its listening event.
  static std::shared_ptr<Server> start(const std::filesystem::path& binary, std::string backend,
                                       const std::vector<std::string>& args, const Env& env, std::stop_token stop);
  ~Server();

  void wait();
  void close();

  const std::string& backend() const { return backend_; }
  const std::string& host() const { return host_; }
  int port() const { return port_; }
  const std::string& url() const { return url_; }
  std::int64_t pid() const { return child_->pid(); }

 private:
  Server(std::filesystem::path binary, std::string backend, std::unique_ptr<Child> child);
  // Waits for the process to exit and for its output to end.
  ExitStatus end();
  void drain_stdout();
  void read_stderr();
  std::string stderr_tail();

  std::filesystem::path binary_;
  std::string backend_;
  std::unique_ptr<Child> child_;
  std::string host_;
  int port_ = 0;
  std::string url_;
  std::atomic<bool> closing_ = false;

  std::mutex lock_;
  std::string stderr_;

  std::mutex ending_;
  bool ended_ = false;
  ExitStatus status_;

  std::thread output_;
  std::thread errors_;
};

// The host of a URL to `host`: the loopback address for every address, IPv6 in brackets.
std::string url_host(const std::string& host);

}  // namespace ggen::detail
