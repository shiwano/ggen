#include "server.hpp"

namespace fs = std::filesystem;

namespace ggen {

GGenServer::GGenServer(std::shared_ptr<detail::Server> server) : server_(std::move(server)) {}

GGenServer::GGenServer(GGenServer&&) noexcept = default;

GGenServer& GGenServer::operator=(GGenServer&& other) noexcept {
  if (this != &other) {
    GGenServer old(std::move(*this));
    server_ = std::move(other.server_);
  }
  return *this;
}

GGenServer::~GGenServer() {
  if (!server_) return;
  try {
    server_->close();
  } catch (...) {
  }
}

const std::string& GGenServer::backend() const { return server_->backend(); }

const std::string& GGenServer::host() const { return server_->host(); }

int GGenServer::port() const { return server_->port(); }

const std::string& GGenServer::url() const { return server_->url(); }

std::int64_t GGenServer::pid() const { return server_->pid(); }

void GGenServer::wait() { server_->wait(); }

void GGenServer::close() { server_->close(); }

}  // namespace ggen

namespace ggen::detail {

Server::Server(fs::path binary, std::string backend, std::unique_ptr<Child> child)
    : binary_(std::move(binary)), backend_(std::move(backend)), child_(std::move(child)) {}

Server::~Server() {
  try {
    close();
  } catch (...) {
  }
}

std::shared_ptr<Server> Server::start(const fs::path& binary, std::string backend, const std::vector<std::string>& args,
                                      const Env& env, std::stop_token stop) {
  std::vector<std::string> arguments{"serve"};
  arguments.insert(arguments.end(), args.begin(), args.end());
  arguments.push_back("--exit-on-stdin-eof");
  std::unique_ptr<Child> child;
  try {
    child = Child::spawn(binary, arguments, env, true);
  } catch (const std::system_error& e) {
    throw GGenError("PROCESS_EXITED", to_utf8(binary) + ": " + e.what());
  }
  std::shared_ptr<Server> server(new Server(binary, std::move(backend), std::move(child)));
  server->errors_ = std::thread([s = server.get()] { s->read_stderr(); });
  std::string line;
  bool ended_line = false;
  {
    std::stop_callback on_stop(stop, [&] { server->child_->kill(); });
    char buffer[4096];
    while (!ended_line) {
      auto n = server->child_->read_stdout(buffer, sizeof buffer);
      if (n == 0) break;
      std::string_view chunk(buffer, n);
      auto end = chunk.find('\n');
      line.append(chunk.substr(0, end));
      ended_line = end != std::string_view::npos;
    }
  }
  server->output_ = std::thread([s = server.get()] { s->drain_stdout(); });
  if (stop.stop_requested()) {
    server->child_->kill();
    server->end();
    throw GGenError("CANCELLED", "the start was stopped");
  }
  if (!ended_line) {
    auto status = server->end();
    throw GGenError("PROCESS_EXITED", to_utf8(binary) + " exited" + status.describe(), std::nullopt, {},
                    server->stderr_tail());
  }
  auto event = json::parse(line, nullptr, false);
  if (!event.is_object() || event.value("event", json()) != "listening" || !event.contains("host") ||
      !event["host"].is_string() || !event.contains("port") || !event["port"].is_number_integer()) {
    server->child_->kill();
    server->end();
    throw GGenError("PROCESS_EXITED", to_utf8(binary) + ": unexpected output: " + line);
  }
  server->host_ = event["host"].get<std::string>();
  server->port_ = event["port"].get<int>();
  server->url_ = "http://" + url_host(server->host_) + ":" + std::to_string(server->port_);
  return server;
}

ExitStatus Server::end() {
  std::lock_guard guard(ending_);
  if (!ended_) {
    for (auto* thread : {&output_, &errors_}) {
      if (thread->joinable()) thread->join();
    }
    status_ = child_->wait();
    child_->close_output();
    ended_ = true;
  }
  return status_;
}

void Server::wait() {
  auto status = end();
  if (closing_ || status.success()) return;
  throw GGenError("PROCESS_EXITED", to_utf8(binary_) + " exited" + status.describe(), std::nullopt, {}, stderr_tail());
}

void Server::close() {
  closing_ = true;
  child_->close_stdin();
  end();
}

void Server::drain_stdout() {
  char buffer[4096];
  while (child_->read_stdout(buffer, sizeof buffer) > 0) {
  }
}

void Server::read_stderr() {
  char buffer[4096];
  while (auto n = child_->read_stderr(buffer, sizeof buffer)) {
    std::lock_guard guard(lock_);
    stderr_.append(buffer, n);
    if (stderr_.size() > STDERR_TAIL) stderr_.erase(0, stderr_.size() - STDERR_TAIL);
  }
}

std::string Server::stderr_tail() {
  std::lock_guard guard(lock_);
  return stderr_;
}

std::string url_host(const std::string& host) {
  if (host == "0.0.0.0") return "127.0.0.1";
  if (host == "::") return "[::1]";
  if (host.find(':') != std::string::npos) return "[" + host + "]";
  return host;
}

}  // namespace ggen::detail
