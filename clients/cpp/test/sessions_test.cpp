#include <atomic>
#include <cerrno>
#include <chrono>
#include <optional>
#include <regex>
#include <thread>

#include "support.hpp"
#include "test.hpp"

#ifndef _WIN32
#include <signal.h>
#include <sys/wait.h>
#endif

using ggen::json;
namespace fs = std::filesystem;

namespace {

void kill_process(std::int64_t pid) {
#ifdef _WIN32
  throw std::runtime_error("cannot kill " + std::to_string(pid));
#else
  ::kill(static_cast<pid_t>(pid), SIGKILL);
  // Leaves the process for the client to reap; fails once it has.
  siginfo_t info;
  while (::waitid(P_PID, static_cast<id_t>(pid), &info, WEXITED | WNOWAIT) != 0 && errno == EINTR) {
  }
#endif
}

std::string replace_all(std::string text, const std::string& from, const std::string& to) {
  for (auto at = text.find(from); at != std::string::npos; at = text.find(from, at + to.size())) {
    text.replace(at, from.size(), to);
  }
  return text;
}

struct Outcome {
  std::optional<ggen::Result> result;
  std::string url;
};

class Run {
 public:
  Run() : bin_("bin"), dir_("sessions") { support::link_binary_dir(bin_.path()); }
  Run(const Run&) = delete;
  Run& operator=(const Run&) = delete;
  ~Run() {
    while (!sessions_.empty()) sessions_.pop_back();
    while (!servers_.empty()) servers_.pop_back();
  }

  void step(const json& raw) {
    auto s = substitute(raw);
    auto expect = s.value("expect", json::object());
    if (expect.contains("error") || expect.contains("cancelled")) {
      auto error = support::error_of([&] { act(s); });
      auto want = expect.contains("cancelled") ? json{{"code", "CANCELLED"}} : expect["error"];
      CHECK_EQ(error.code(), want["code"].get<std::string>());
      if (want.contains("field")) CHECK_EQ(error.field().value_or(""), want["field"].get<std::string>());
      if (want.contains("stderr")) {
        CHECK(std::regex_search(error.process_stderr(), std::regex(want["stderr"].get<std::string>())));
      }
      return;
    }
    auto outcome = act(s);
    if (expect.contains("url")) {
      auto pattern = expect["url"].get<std::string>();
      if (!std::regex_search(outcome.url, std::regex(pattern))) {
        throw t::Failure(outcome.url + " does not match " + pattern);
      }
    }
    if (expect.contains("outputs")) support::check_outputs(outcome.result.value(), expect["outputs"]);
    if (expect.value("expires", false)) {
      auto deadline = std::chrono::steady_clock::now() + std::chrono::seconds(30);
      for (const auto& [name, output] : outcome.result.value().outputs()) {
        for (const auto& file : support::files(output)) {
          auto path = file.file();
          while (fs::exists(path)) {
            if (std::chrono::steady_clock::now() > deadline) throw t::Failure(path.string() + " outlived output_ttl");
            std::this_thread::sleep_for(std::chrono::milliseconds(50));
          }
        }
      }
    }
  }

 private:
  json substitute(const json& value) const {
    if (value.is_string()) {
      auto text = replace_all(value.get<std::string>(), "{dir}", ggen::detail::to_utf8(dir_.path()));
      return servers_.empty() ? text : replace_all(text, "{url}", servers_.back().url());
    }
    if (value.is_array()) {
      json out = json::array();
      for (const auto& v : value) out.push_back(substitute(v));
      return out;
    }
    if (value.is_object()) {
      if (value.contains("$repeat")) return std::string(value["$repeat"].get<std::size_t>(), 'a');
      json out = json::object();
      for (const auto& [k, v] : value.items()) out[k] = substitute(v);
      return out;
    }
    return value;
  }

  // Sets what `open` and `serve` share.
  template <typename O>
  void set(O& options, const json& spec) const {
    options.binary_dir = bin_.path();
    for (const auto& dir : spec.value("modelDir", json::array())) {
      options.model_dirs.push_back(ggen::detail::from_utf8(dir.get<std::string>()));
    }
    if (spec.contains("device")) options.device = spec["device"].get<int>();
    if (spec.contains("apiKey")) options.api_key = spec["apiKey"].get<std::string>();
    if (spec.contains("url")) return;
    options.backend = "cpu";
    options.engine = "fake";
    if (options.model_dirs.empty()) options.model_dirs = {dir_ / "models"};
  }

  ggen::Job submit(const json& job, std::function<void(const ggen::Progress&)> on_progress = {}) {
    return sessions_.back().submit(job["kind"].get<std::string>(),
                                   {.inputs = job["inputs"],
                                    .components = job.value("components", json(nullptr)),
                                    .id = job.value("id", std::string()),
                                    .on_progress = std::move(on_progress)});
  }

  Outcome act(const json& s) {
    if (s.contains("write")) {
      for (const auto& [path, text] : s["write"].items()) support::write_file(dir_ / path, text.get<std::string>());
    } else if (s.contains("serve")) {
      ggen::ServeOptions options;
      set(options, s["serve"]);
      options.host = s["serve"].value("host", std::string());
      servers_.push_back(ggen::GGen::serve(std::move(options)));
      return {std::nullopt, servers_.back().url()};
    } else if (s.contains("open")) {
      const auto& o = s["open"];
      ggen::Options options;
      set(options, o);
      if (o.contains("url")) options.url = o["url"].get<std::string>();
      if (o.contains("outputTtl")) options.output_ttl = o["outputTtl"].get<int>();
      sessions_.push_back(ggen::GGen::open(std::move(options)));
    } else if (s.contains("run")) {
      return {submit(s["run"]).result(), {}};
    } else if (s.contains("start")) {
      auto running = std::make_shared<std::atomic<bool>>(false);
      started_ = submit(s["start"], [running](const ggen::Progress& p) {
        if (p.fraction) *running = true;
      });
      while (!*running) {
        if (started_->done()) {
          started_->result();
          throw t::Failure("the job ended");
        }
        std::this_thread::sleep_for(std::chrono::milliseconds(5));
      }
    } else if (s.contains("cancel")) {
      started_->cancel();
      CHECK_EQ(support::error_of([&] { started_->result(); }).code(), std::string("CANCELLED"));
    } else if (s.contains("kill")) {
      kill_process(s["kill"] == "server" ? servers_.back().pid() : sessions_.back().pid());
    } else if (s.contains("close")) {
      sessions_.back().close();
      sessions_.pop_back();
    } else if (s.contains("closeServer")) {
      servers_.back().close();
    } else if (s.contains("waitServer")) {
      servers_.back().wait();
    } else {
      throw std::runtime_error("no action in " + s.dump());
    }
    return {};
  }

  support::TempDir bin_;
  support::TempDir dir_;
  std::vector<ggen::GGenServer> servers_;
  std::vector<ggen::GGen> sessions_;
  std::optional<ggen::Job> started_;
};

void run_case(const json& c) {
  Run run;
  int index = 0;
  for (const auto& s : c["steps"]) {
    auto at = "step " + std::to_string(index++) + ": ";
    try {
      run.step(s);
    } catch (const std::exception& e) {
      throw t::Failure(at + e.what());
    }
  }
}

}  // namespace

void register_sessions_cases() {
  auto cases = json::parse(support::read_file(support::root() / "tests" / "conformance" / "sessions.json"));
  for (const auto& c : cases["cases"]) {
    std::vector<std::string> tags{"server"};
    for (const auto& s : c["steps"]) {
      if (s.contains("kill")) {
        tags.push_back("posix");
        break;
      }
    }
    t::cases().push_back({"sessions: " + c["name"].get<std::string>(), tags, [c] { run_case(c); }});
  }
}
