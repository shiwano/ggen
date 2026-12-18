#include <algorithm>
#include <chrono>
#include <cstdlib>
#include <iostream>
#include <regex>
#include <thread>

#include "support.hpp"
#include "test.hpp"

#ifndef _WIN32
#include <signal.h>
#endif

using ggen::json;
using support::error_of;
namespace fs = std::filesystem;

namespace {

const std::string KEY = "conformance-key";

void set_env(const std::string& name, const std::string& value) {
#ifdef _WIN32
  _putenv_s(name.c_str(), value.c_str());
#else
  ::setenv(name.c_str(), value.c_str(), 1);
#endif
}

fs::path fake_provider() {
  return support::root() / "target" / "debug" /
         (ggen::detail::is_windows() ? "ggen-fake-provider.exe" : "ggen-fake-provider");
}

std::string read_all(ggen::detail::Child& child, bool err) {
  std::string text;
  char buffer[4096];
  while (auto n = err ? child.read_stderr(buffer, sizeof buffer) : child.read_stdout(buffer, sizeof buffer)) {
    text.append(buffer, n);
  }
  return text;
}

// `ggen-fake-provider runpod`, which `ggen` reaches through the environment until the object ends.
class FakeRunpod {
 public:
  FakeRunpod() {
    child_ = ggen::detail::Child::spawn(
        fake_provider(),
        {"runpod", "--ggen", ggen::detail::to_utf8(support::binary()), "--api-key", KEY, "--lease-ttl", "1"}, {}, true);
    errors_ = std::thread([this] { std::cerr << read_all(*child_, true); });
    std::string line;
    char c = 0;
    while (child_->read_stdout(&c, 1) == 1 && c != '\n') line += c;
    output_ = std::thread([this] { read_all(*child_, false); });
    auto started = json::parse(line, nullptr, false);
    if (!started.is_object() || !started.contains("control")) {
      end();
      throw std::runtime_error("ggen-fake-provider printed " + line);
    }
    for (const auto& [name, value] : started["env"].items()) set_env(name, value.get<std::string>());
    set_env("RUNPOD_API_KEY", KEY);
    control_ = started["control"].get<std::string>();
  }

  FakeRunpod(const FakeRunpod&) = delete;
  FakeRunpod& operator=(const FakeRunpod&) = delete;
  ~FakeRunpod() { end(); }

  // Calls the control API and gives its JSON body.
  json call(const std::string& method, const std::string& path, const json& body = nullptr) const {
    std::vector<std::string> args{"--silent", "--show-error", "--fail", "-X", method};
    if (!body.is_null())
      args.insert(args.end(), {"-H", "Content-Type: application/json", "--data-binary", body.dump()});
    args.push_back(control_ + "/" + path);
    auto curl = ggen::detail::Child::spawn("curl", args, {}, false, true);
    auto out = read_all(*curl, false);
    auto err = read_all(*curl, true);
    if (!curl->wait().success()) throw std::runtime_error(method + " " + path + ": " + err + out);
    return json::parse(out);
  }

  json pods() const { return call("GET", "instances"); }

 private:
  void end() {
    child_->close_stdin();
    if (output_.joinable()) output_.join();
    if (errors_.joinable()) errors_.join();
    child_->wait();
  }

  std::unique_ptr<ggen::detail::Child> child_;
  std::thread errors_;
  std::thread output_;
  std::string control_;
};

// The sessions a case opened, closed last first.
struct Sessions {
  std::vector<ggen::GGen> open;
  ~Sessions() {
    while (!open.empty()) {
      open.back().close();
      open.pop_back();
    }
  }
};

json instance_json(const ggen::Instance& i) {
  return {{"provider", i.provider}, {"id", i.id},
          {"name", i.name},         {"gpu", i.gpu},
          {"status", i.status},     {"createdAt", i.created_at},
          {"url", i.url},           {"jobs", i.jobs ? json(*i.jobs) : json(nullptr)}};
}

json instances_json(const std::vector<ggen::Instance>& instances) {
  json array = json::array();
  for (const auto& i : instances) array.push_back(instance_json(i));
  return array;
}

void contains_all(const json& actual, const json& expected, const std::string& path) {
  if (!actual.is_array() || actual.size() != expected.size()) {
    throw t::Failure(path + ": " + actual.dump() + " does not have " + std::to_string(expected.size()) + " items");
  }
  for (std::size_t i = 0; i < expected.size(); ++i) {
    support::contains(actual[i], expected[i], path + "[" + std::to_string(i) + "]");
  }
}

json step(const json& s, Sessions& sessions, const FakeRunpod& fake, const fs::path& bin) {
  auto optional = [](const json& object, const char* key) -> std::optional<std::string> {
    if (!object.contains(key)) return std::nullopt;
    return object[key].get<std::string>();
  };
  if (s.contains("fake")) {
    fake.call("PATCH", "state", s["fake"]);
    return json::object();
  }
  if (s.contains("open")) {
    const auto& o = s["open"];
    ggen::RunpodOptions runpod;
    if (o["gpu"].is_string()) {
      runpod.gpu = {o["gpu"].get<std::string>()};
    } else {
      runpod.gpu = o["gpu"].get<std::vector<std::string>>();
    }
    runpod.name = optional(o, "name");
    if (o.contains("containerDisk")) runpod.container_disk = o["containerDisk"].get<int>();
    if (o.contains("unusedTimeout")) runpod.unused_timeout = o["unusedTimeout"].get<int>();
    runpod.api_key = optional(o, "apiKey");
    auto provision = std::make_shared<std::vector<std::string>>();
    ggen::Options options;
    options.binary_dir = bin;
    options.runpod = runpod;
    options.hf_token = optional(o, "hfToken");
    options.civitai_token = optional(o, "civitaiToken");
    options.api_key = optional(o, "ggenApiKey");
    options.on_provision = [provision](const ggen::Provision& p) {
      if (provision->empty() || provision->back() != p.status) provision->push_back(p.status);
    };
    sessions.open.push_back(ggen::GGen::open(std::move(options)));
    return {{"provision", *provision}};
  }
  if (s.contains("connect")) {
    const auto& o = s["connect"];
    auto name = o["name"].get<std::string>();
    auto instances = ggen::GGen::instances({.binary_dir = bin});
    auto found = std::find_if(instances.begin(), instances.end(), [&](const auto& i) { return i.name == name; });
    if (found == instances.end()) throw t::Failure("no instance named " + name);
    ggen::Options options;
    options.binary_dir = bin;
    options.url = found->url;
    options.api_key = optional(o, "ggenApiKey");
    sessions.open.push_back(ggen::GGen::open(std::move(options)));
    return json::object();
  }
  if (s.contains("generate")) {
    auto result =
        sessions.open.back().generate(s["generate"]["kind"].get<std::string>(), {.inputs = s["generate"]["inputs"]});
    json outputs = json::object();
    for (const auto& [name, output] : result.outputs()) {
      json o{{"type", output.type}, {"mediaType", output.media_type}};
      if (output.width) o["width"] = *output.width;
      if (output.height) o["height"] = *output.height;
      outputs[name] = o;
    }
    return {{"outputs", outputs}};
  }
  if (s.contains("close")) {
    sessions.open.back().close();
    sessions.open.pop_back();
    return json::object();
  }
  if (s.contains("instances")) {
    auto instances = ggen::GGen::instances({.binary_dir = bin, .runpod_api_key = optional(s["instances"], "apiKey")});
    return {{"instances", instances_json(instances)}};
  }
  if (s.contains("stop")) {
    const auto& o = s["stop"];
    auto stopped = ggen::GGen::stop_instances({.names = o.value("names", std::vector<std::string>{}),
                                               .force = o.value("force", false),
                                               .binary_dir = bin,
                                               .runpod_api_key = optional(o, "apiKey")});
    return {{"stopped", instances_json(stopped)}};
  }
  throw std::runtime_error("no action in " + s.dump());
}

void run_case(const json& c) {
  support::TempDir bin("bin");
  support::link_binary_dir(bin.path());
  FakeRunpod fake;
  Sessions sessions;
  int index = 0;
  for (const auto& s : c["steps"]) {
    auto at = "step " + std::to_string(index++);
    auto expect = s.value("expect", json::object());
    json result = json::object();
    try {
      result = step(s, sessions, fake, bin.path());
      if (expect.contains("error")) throw t::Failure(at + ": expected a failure");
    } catch (const ggen::GGenError& e) {
      if (!expect.contains("error")) throw;
      const auto& error = expect["error"];
      if (e.code() != error["code"].get<std::string>()) {
        throw t::Failure(at + ": " + e.code() + " != " + error["code"].dump() + ": " + e.what());
      }
      if (error.contains("message") && !std::regex_search(e.what(), std::regex(error["message"].get<std::string>()))) {
        throw t::Failure(at + ": " + e.what() + " does not match " + error["message"].dump());
      }
    }
    if (expect.contains("provision") && result["provision"] != expect["provision"]) {
      throw t::Failure(at + ".provision: " + result["provision"].dump() + " != " + expect["provision"].dump());
    }
    if (expect.contains("outputs")) support::contains(result["outputs"], expect["outputs"], at + ".outputs");
    if (expect.contains("instances")) contains_all(result["instances"], expect["instances"], at + ".instances");
    if (expect.contains("stopped")) contains_all(result["stopped"], expect["stopped"], at + ".stopped");
    if (expect.contains("created")) contains_all(fake.call("GET", "created"), expect["created"], at + ".created");
    if (expect.contains("pods")) contains_all(fake.pods(), expect["pods"], at + ".pods");
  }
}

struct Thrown : std::runtime_error {
  using std::runtime_error::runtime_error;
};

}  // namespace

void register_runpod_cases() {
  auto cases = json::parse(support::read_file(support::root() / "tests" / "conformance" / "runpod.json"));
  for (const auto& c : cases["cases"]) {
    t::cases().push_back({"runpod: " + c["name"].get<std::string>(), {"server"}, [c] { run_case(c); }});
  }
}

#ifndef _WIN32
TEST("the Pod of a session that exits unexpectedly stops once its lease expires", "server", "posix") {
  support::TempDir bin("bin");
  support::link_binary_dir(bin.path());
  FakeRunpod fake;
  fake.call("PATCH", "state", {{"placeable", {"A"}}});
  ggen::Options options;
  options.binary_dir = bin.path();
  options.runpod = ggen::RunpodOptions{.gpu = {"A"}, .name = "crash"};
  auto g = ggen::GGen::open(std::move(options));
  ::kill(static_cast<pid_t>(g.pid()), SIGKILL);
  g.close();
  CHECK_EQ(fake.pods().size(), std::size_t{1});
  std::this_thread::sleep_for(std::chrono::milliseconds(1500));
  auto stopped = ggen::GGen::stop_instances({.names = {"crash"}, .binary_dir = bin.path()});
  CHECK_EQ(stopped.size(), std::size_t{1});
  CHECK_EQ(stopped[0].name, std::string("crash"));
  CHECK(fake.pods().empty());
}
#endif

TEST("a throwing on_provision fails open and the Pod is stopped", "server") {
  support::TempDir bin("bin");
  support::link_binary_dir(bin.path());
  FakeRunpod fake;
  fake.call("PATCH", "state", {{"placeable", {"A"}}});
  ggen::Options options;
  options.binary_dir = bin.path();
  options.runpod = ggen::RunpodOptions{.gpu = {"A"}};
  options.on_provision = [](const ggen::Provision&) { throw Thrown("from on_provision"); };
  CHECK_THROWS(Thrown, thrown, ggen::GGen::open(std::move(options)));
  CHECK_EQ(std::string(thrown.what()), std::string("from on_provision"));
  for (int i = 0; i < 100 && !fake.pods().empty(); ++i) std::this_thread::sleep_for(std::chrono::milliseconds(100));
  CHECK(fake.pods().empty());
}

TEST("options of another mode or out of range are INPUT_INVALID on their field") {
  support::TempDir bin("bin");
  auto base = [&] {
    ggen::Options options;
    options.binary_dir = bin.path();
    options.download = false;
    options.runpod = ggen::RunpodOptions{.gpu = {"A"}};
    return options;
  };
  std::vector<std::pair<ggen::Options, std::string>> invalid;
  auto add = [&](const std::string& field, const std::function<void(ggen::Options&)>& change) {
    auto options = base();
    change(options);
    invalid.emplace_back(std::move(options), field);
  };
  add("model_dirs", [&](ggen::Options& o) { o.model_dirs = {bin.path()}; });
  add("url", [](ggen::Options& o) { o.url = "http://x"; });
  add("runpod.name", [](ggen::Options& o) { o.runpod->name = "Bad"; });
  add("runpod.gpu", [](ggen::Options& o) { o.runpod->gpu = {}; });
  add("runpod.gpu", [](ggen::Options& o) { o.runpod->gpu = {"A", ""}; });
  add("runpod.container_disk", [](ggen::Options& o) { o.runpod->container_disk = 0; });
  add("runpod.unused_timeout", [](ggen::Options& o) { o.runpod->unused_timeout = 59; });
  add("on_provision", [](ggen::Options& o) {
    o.runpod.reset();
    o.on_provision = [](const ggen::Provision&) {};
  });
  for (auto& [options, field] : invalid) {
    auto error = error_of([&] { ggen::GGen::open(std::move(options)); });
    CHECK_EQ(error.code(), std::string("INPUT_INVALID"));
    CHECK_EQ(error.field().value_or(""), field);
  }
  auto names = error_of([&] { ggen::GGen::stop_instances({.names = {"ok", "Bad"}, .binary_dir = bin.path()}); });
  CHECK_EQ(names.code(), std::string("INPUT_INVALID"));
  CHECK_EQ(names.field().value_or(""), std::string("names"));
}
