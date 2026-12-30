#include "http.hpp"

#include <algorithm>
#include <system_error>
#include <thread>

#include "process.hpp"
#include "util.hpp"

namespace ggen::detail {

namespace {

std::filesystem::path curl(bool& search) {
  search = true;
  if (!is_windows()) return "curl";
  // CreateProcess looks in the caller's directories before PATH; the system's curl comes first.
  if (auto root = env("SystemRoot")) {
    auto system = from_utf8(*root) / "System32" / "curl.exe";
    std::error_code error;
    if (std::filesystem::exists(system, error)) {
      search = false;
      return system;
    }
  }
  return "curl.exe";
}

std::string trim(std::string text) {
  while (!text.empty() && (text.back() == '\n' || text.back() == '\r' || text.back() == ' ')) text.pop_back();
  auto line = text.rfind('\n');
  return line == std::string::npos ? text : text.substr(line + 1);
}

}  // namespace

void http_get(const std::string& url, const std::function<void(std::string_view)>& sink, std::stop_token stop,
              std::chrono::milliseconds idle_timeout) {
  if (stop.stop_requested()) throw Stopped();
  bool search = true;
  auto program = curl(search);
  std::vector<std::string> args{"-q",
                                "--silent",
                                "--no-buffer",
                                "--show-error",
                                "--fail",
                                "--location",
                                "--max-redirs",
                                "5",
                                "--proto",
                                "=http,https",
                                "--proto-redir",
                                "=http,https",
                                "--connect-timeout",
                                "30",
                                "--speed-time",
                                std::to_string(std::chrono::ceil<std::chrono::seconds>(idle_timeout).count()),
                                "--speed-limit",
                                "1",
                                "--",
                                url};
  std::unique_ptr<Child> child;
  try {
    child = Child::spawn(program, args, {}, false, search);
  } catch (const std::system_error& e) {
    throw HttpError(std::string("cannot run curl: ") + e.what());
  }
  std::stop_callback on_stop(stop, [&] { child->kill(); });
  std::string errors;
  std::thread reader([&] {
    char buffer[4096];
    while (auto n = child->read_stderr(buffer, sizeof buffer)) {
      if (errors.size() < 65536) errors.append(buffer, n);
    }
  });
  std::exception_ptr failure;
  try {
    std::string buffer(1 << 16, '\0');
    while (auto n = child->read_stdout(buffer.data(), buffer.size())) sink(std::string_view(buffer.data(), n));
  } catch (...) {
    failure = std::current_exception();
    child->kill();
  }
  reader.join();
  auto status = child->wait();
  if (failure) std::rethrow_exception(failure);
  if (stop.stop_requested()) throw Stopped();
  if (status.success()) return;
  constexpr std::string_view marker = "returned error: ";
  if (auto at = errors.find(marker); at != std::string::npos) {
    auto code = errors.substr(at + marker.size(), 3);
    if (code.size() == 3 && std::all_of(code.begin(), code.end(), [](char c) { return c >= '0' && c <= '9'; })) {
      throw HttpError("HTTP " + code);
    }
  }
  auto message = trim(errors);
  throw HttpError(message.empty() ? "curl exited" + status.describe() : message);
}

}  // namespace ggen::detail
