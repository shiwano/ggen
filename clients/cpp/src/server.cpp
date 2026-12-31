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

Server::Server(const fs::path& binary, std::string backend, const std::vector<std::string>& args, const Env& env)
    : daemon_(binary, "serve", args, env), backend_(std::move(backend)) {}

Server::~Server() {
  try {
    close();
  } catch (...) {
  }
}

std::shared_ptr<Server> Server::start(const fs::path& binary, std::string backend, const std::vector<std::string>& args,
                                      const Env& env, std::stop_token stop) {
  auto arguments = args;
  arguments.push_back("--exit-on-stdin-eof");
  std::shared_ptr<Server> server(new Server(binary, std::move(backend), arguments, env));
  auto& child = server->daemon_.child();
  std::string line;
  bool ended_line = false;
  {
    std::stop_callback on_stop(stop, [&] { child.kill(); });
    char buffer[4096];
    while (!ended_line) {
      auto n = child.read_stdout(buffer, sizeof buffer);
      if (n == 0) break;
      std::string_view chunk(buffer, n);
      auto end = chunk.find('\n');
      line.append(chunk.substr(0, end));
      ended_line = end != std::string_view::npos;
    }
  }
  server->output_ = std::thread([s = server.get()] { s->drain_stdout(); });
  if (stop.stop_requested()) {
    child.kill();
    server->end();
    throw GGenError("CANCELLED", "the start was stopped");
  }
  if (!ended_line) throw server->daemon_.exit_error(server->end());
  auto event = json::parse(line, nullptr, false);
  if (!event.is_object() || event.value("event", json()) != "listening" || !event.contains("host") ||
      !event["host"].is_string() || !event.contains("port") || !event["port"].is_number_integer()) {
    child.kill();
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
    if (output_.joinable()) output_.join();
    status_ = daemon_.wait();
    daemon_.child().close_output();
    ended_ = true;
  }
  return status_;
}

void Server::wait() {
  auto status = end();
  if (closing_ || status.success()) return;
  throw daemon_.exit_error(status);
}

void Server::close() {
  closing_ = true;
  daemon_.child().close_stdin();
  end();
}

void Server::drain_stdout() {
  char buffer[4096];
  while (daemon_.child().read_stdout(buffer, sizeof buffer) > 0) {
  }
}

std::string url_host(const std::string& host) {
  if (host == "0.0.0.0") return "127.0.0.1";
  if (host == "::") return "[::1]";
  if (host.find(':') != std::string::npos) return "[" + host + "]";
  return host;
}

}  // namespace ggen::detail
