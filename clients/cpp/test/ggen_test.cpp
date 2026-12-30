#include <atomic>
#include <chrono>
#include <future>
#include <mutex>
#include <thread>

#include "binary.hpp"
#include "support.hpp"
#include "test.hpp"

#ifndef _WIN32
#include <dirent.h>
#include <netinet/in.h>
#include <signal.h>
#include <sys/socket.h>
#include <sys/wait.h>
#include <unistd.h>
#endif

using ggen::json;
using support::error_of;
namespace fs = std::filesystem;

namespace {

json image() { return {{"prompt", "A white ceramic teapot."}, {"width", 256}, {"height", 256}}; }

ggen::RunOptions image_options(int seed) {
  ggen::RunOptions options{.inputs = image()};
  options.inputs["seed"] = seed;
  return options;
}

ggen::RunOptions rain() { return {.inputs = {{"prompt", "Rain."}, {"steps", 1000}}}; }

ggen::RunOptions speech() {
  return {.inputs = {{"prompt", "Hello."},
                     {"references", json::array({{{"audio", ggen::detail::to_utf8(support::media("voice.wav"))}}})}}};
}

// Resubmits the job `id`, which fails with a conflict while the job runs, until it ended.
ggen::Result wait_until_ended(ggen::GGen& g, const std::string& id) {
  for (int i = 0; i < 500; ++i) {
    try {
      auto options = rain();
      options.id = id;
      return g.run("stable_audio/audio.generate", options);
    } catch (const ggen::GGenError& e) {
      if (e.code() != "JOB_CONFLICT") throw;
      std::this_thread::sleep_for(std::chrono::milliseconds(20));
    }
  }
  throw std::runtime_error("job " + id + " still runs");
}

#ifndef _WIN32
std::size_t open_descriptors() {
  std::size_t count = 0;
  for (const auto& entry : fs::directory_iterator("/dev/fd")) {
    (void)entry;
    ++count;
  }
  return count;
}
#endif

}  // namespace

TEST("outputs can be read, streamed and saved, and unsaved ones go at close", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  auto kept = image_options(1);
  kept.id = "kept";
  auto first = g.run("krea2/image.generate", kept);
  auto second = g.run("krea2/image.generate", image_options(2));
  auto bytes = first.at("image").bytes();
  CHECK_EQ(static_cast<std::int64_t>(bytes.size()), first.at("image").size);
  auto stream = first.at("image").open();
  std::vector<std::uint8_t> streamed((std::istreambuf_iterator<char>(stream)), std::istreambuf_iterator<char>());
  CHECK(streamed == bytes);

  auto saved = fake.out() / "nested" / "teapot.png";
  CHECK_EQ(first.at("image").save(saved), saved);
  CHECK_EQ(first.at("image").file(), saved);
  auto again = g.run("krea2/image.generate", kept);
  CHECK_EQ(again.at("image").file(), saved);
  CHECK(again.at("image").bytes() == bytes);
  auto moved = fake.out() / "moved.png";
  again.at("image").save(moved);
  CHECK_EQ(first.at("image").file(), moved);

  auto other = g.run("krea2/image.generate", image_options(3));
  auto overwritten = fake.out() / "overwritten.png";
  other.at("image").save(overwritten);
  first.at("image").save(overwritten);
  CHECK_THROWS(fs::filesystem_error, gone, other.at("image").file());
  CHECK(std::string(gone.what()).find("no longer holds image") != std::string::npos);

  auto unsaved = second.at("image").file();
  g.close();
  CHECK(!fs::exists(unsaved));
  CHECK(fs::exists(overwritten));
}

TEST("a job and its unsaved outputs go after output_ttl", "server") {
  support::Fake fake;
  auto options = fake.options();
  options.output_ttl = 2;
  auto g = ggen::GGen::open(options);
  auto run = [&](const std::string& id) {
    auto job = image_options(1);
    job.id = id;
    return g.run("krea2/image.generate", job);
  };
  auto kept = run("kept");
  auto saved = kept.at("image").save(fake.out() / "teapot.png");
  auto unsaved = run("unsaved").at("image").file();
  auto deadline = std::chrono::steady_clock::now() + std::chrono::seconds(30);
  while (fs::exists(unsaved) && std::chrono::steady_clock::now() < deadline) {
    std::this_thread::sleep_for(std::chrono::milliseconds(50));
  }
  CHECK(!fs::exists(unsaved));
  CHECK_EQ(kept.at("image").file(), saved);
  CHECK(fs::exists(saved));
  CHECK(run("kept").at("image").file() != saved);
}

TEST("jobs run concurrently and report status and progress", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  std::mutex lock;
  std::vector<ggen::Progress> seen;
  auto options = image_options(1);
  options.inputs["steps"] = 40;
  options.on_progress = [&](const ggen::Progress& p) {
    std::lock_guard guard(lock);
    seen.push_back(p);
  };
  auto picture = g.submit("krea2/image.generate", options);
  auto voice = g.submit("qwen3_tts/audio.speech", speech());
  CHECK_EQ(*picture.result().at("image").width, 256);
  CHECK_EQ(*voice.result().at("audio").channels, 1);
  std::lock_guard guard(lock);
  CHECK_EQ(seen.at(0).status, std::string("queued"));
  CHECK(std::any_of(seen.begin(), seen.end(),
                    [](const ggen::Progress& p) { return p.status == "running" && p.fraction.has_value(); }));
}

TEST("jobs run from several threads", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  std::vector<std::future<int>> widths;
  for (int i = 0; i < 3; ++i) {
    widths.push_back(std::async(
        std::launch::async, [&g, i] { return *g.run("krea2/image.generate", image_options(i)).at("image").width; }));
  }
  for (auto& width : widths) CHECK_EQ(width.get(), 256);
}

TEST("a stop request or cancel cancels the job", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  std::stop_source stop;
  auto dropped = rain();
  dropped.id = "dropped";
  dropped.stop_token = stop.get_token();
  dropped.on_progress = [&](const ggen::Progress& p) {
    if (p.fraction) stop.request_stop();
  };
  auto error = error_of([&] { g.run("stable_audio/audio.generate", dropped); });
  CHECK_EQ(error.code(), std::string("CANCELLED"));
  CHECK_EQ(error_of([&] { wait_until_ended(g, "dropped"); }).code(), std::string("CANCELLED"));

  auto job = g.submit("stable_audio/audio.generate", rain());
  job.cancel();
  CHECK_EQ(error_of([&] { job.result(); }).code(), std::string("CANCELLED"));
  CHECK(job.done());
  job.cancel();

  std::stop_source stopped;
  stopped.request_stop();
  auto early = rain();
  early.stop_token = stopped.get_token();
  CHECK_EQ(error_of([&] { g.run("stable_audio/audio.generate", early); }).code(), std::string("CANCELLED"));
  auto finished = image_options(1);
  finished.id = "finished";
  g.run("krea2/image.generate", finished);
  finished.stop_token = stopped.get_token();
  CHECK_EQ(error_of([&] { g.run("krea2/image.generate", finished); }).code(), std::string("CANCELLED"));
  CHECK(g.run("krea2/image.generate", image_options(1)).contains("image"));
}

TEST("close cancels running jobs", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  auto job = g.submit("stable_audio/audio.generate", rain());
  std::this_thread::sleep_for(std::chrono::milliseconds(100));
  g.close();
  CHECK_EQ(error_of([&] { job.result(); }).code(), std::string("CANCELLED"));
  CHECK(g.closed());
  CHECK(g.exited());
  g.close();
  CHECK_EQ(error_of([&] { g.run("krea2/image.generate", image_options(1)); }).code(), std::string("PROCESS_EXITED"));
}

#ifndef _WIN32
TEST("a process that died fails jobs with PROCESS_EXITED and its stderr", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  CHECK(!g.exited());
  auto job = g.submit("stable_audio/audio.generate", rain());
  std::this_thread::sleep_for(std::chrono::milliseconds(100));
  ::kill(static_cast<pid_t>(g.pid()), SIGKILL);
  auto running = error_of([&] { job.result(); });
  CHECK(g.exited());
  CHECK(!g.closed());
  auto after = error_of([&] { g.run("krea2/image.generate", image_options(1)); });
  for (const auto& e : {running, after}) {
    CHECK_EQ(e.code(), std::string("PROCESS_EXITED"));
    CHECK(std::string(e.what()).find("with SIGKILL") != std::string::npos);
  }
}
#endif

TEST("a job ID resubmitted while running is a conflict", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  auto first = image_options(1);
  first.inputs["steps"] = 10;
  first.id = "same";
  auto job = g.submit("krea2/image.generate", first);
  CHECK_EQ(error_of([&] { g.submit("krea2/image.generate", first); }).code(), std::string("JOB_CONFLICT"));
  CHECK(job.result().contains("image"));
}

TEST("a job ID that is not UTF-8 is refused before sending", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  auto options = image_options(1);
  options.id = "\xff";
  auto error = error_of([&] { g.submit("krea2/image.generate", options); });
  CHECK_EQ(error.code(), std::string("INPUT_INVALID"));
  CHECK_EQ(error.field().value_or(""), std::string("id"));
}

TEST("a number that is not finite is refused before sending", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  auto options = image_options(1);
  options.inputs["seed"] = std::nan("");
  auto error = error_of([&] { g.submit("krea2/image.generate", options); });
  CHECK_EQ(error.code(), std::string("INPUT_INVALID"));
}

TEST("a progress callback that throws fails only its own job", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  auto thrown = rain();
  thrown.id = "thrown";
  thrown.on_progress = [](const ggen::Progress& p) {
    if (p.fraction) throw std::invalid_argument("callback");
  };
  auto job = g.submit("stable_audio/audio.generate", thrown);
  CHECK_THROWS(std::invalid_argument, raised, job.result());
  CHECK_EQ(std::string(raised.what()), std::string("callback"));
  CHECK(g.run("krea2/image.generate", image_options(1)).contains("image"));
  CHECK_EQ(error_of([&] { wait_until_ended(g, "thrown"); }).code(), std::string("CANCELLED"));
}

TEST("waiting or closing in a callback is refused and leaves the session open", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  for (int which = 0; which < 3; ++which) {
    auto options = image_options(1);
    options.on_progress = [&](const ggen::Progress& p) {
      if (p.status != "running") return;
      if (which == 0) g.run("krea2/image.generate", image_options(2));
      if (which == 1) g.health();
      if (which == 2) g.close();
    };
    auto job = g.submit("krea2/image.generate", options);
    CHECK_THROWS(std::logic_error, refused, job.result());
    CHECK(!g.closed());
  }
  CHECK(g.run("krea2/image.generate", image_options(1)).contains("image"));
}

TEST("a request over the session's line limit is refused before sending", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  auto options = image_options(1);
  options.inputs["prompt"] = std::string(17 << 20, 'a');
  CHECK_EQ(error_of([&] { g.run("krea2/image.generate", options); }).code(), std::string("PAYLOAD_TOO_LARGE"));
  CHECK(g.run("krea2/image.generate", image_options(1)).contains("image"));
}

TEST("a request nested beyond what the session parses fails", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  for (int depth : {127, 128}) {
    json inner = 0;
    for (int i = 0; i < depth - 3; ++i) inner = json::array({inner});
    auto options = image_options(1);
    options.inputs["x"] = inner;
    CHECK_EQ(error_of([&] { g.run("krea2/image.generate", options); }).code(), std::string("INPUT_INVALID"));
  }
  CHECK(g.run("krea2/image.generate", image_options(1)).contains("image"));
}

TEST("the formats of a video choose its outputs", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  ggen::RunOptions options{.inputs = {{"prompt", "Steam."}, {"width", 64}, {"height", 64}, {"length", 9}},
                           .formats = {{"images", "png"}}};
  auto frames = g.run("ltx2/video.generate", options);
  CHECK(!frames.contains("video"));
  CHECK_EQ(frames.at("frames").items.size(), std::size_t{9});
  CHECK_EQ(frames.at("frames").items[0].name, std::string("frames/0"));
  CHECK(frames.at("frames").items[8].bytes().size() > 0);
  CHECK_THROWS(std::logic_error, no_file, frames.at("frames").file());
  options.formats = {{"image", "png"}, {"frame", 3}};
  auto frame = g.run("ltx2/video.generate", options);
  CHECK(!frame.contains("frames"));
  CHECK_EQ(frame.at("image").media_type, std::string("image/png"));
  options.formats = {{"video", "webm"}, {"frames", {0, -1}}};
  auto beside = g.run("ltx2/video.generate", options);
  CHECK_EQ(beside.at("video").media_type, std::string("video/webm"));
  CHECK_EQ(beside.at("frames").items.size(), std::size_t{2});
  options.formats = {{"audio", "wav"}};
  auto audio = g.run("ltx2/video.generate", options);
  CHECK(!audio.contains("video"));
  CHECK_EQ(audio.at("audio").media_type, std::string("audio/wav"));
  options.formats = nullptr;
  auto video = g.run("ltx2/video.generate", options);
  CHECK_EQ(video.at("video").media_type, std::string("video/webm"));
  CHECK(!video.contains("frames"));
  CHECK(video.find("frames") == nullptr);
  CHECK_THROWS(std::out_of_range, missing, video.at("frames"));
}

TEST("the request of a result has the upload of each media input", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  auto result = g.run("qwen3_tts/audio.speech", speech());
  auto references = result.request().at("inputs").at("references");
  CHECK_EQ(references.size(), std::size_t{1});
  CHECK(references[0].at("audio").at("upload").get<std::string>().starts_with("sha256:"));
  CHECK(result.request().at("inputs").contains("seed"));
}

TEST("download false fetches no weights", "server") {
  support::Fake fake;
  auto options = fake.options();
  options.download = false;
  auto g = ggen::GGen::open(options);
  CHECK_EQ(error_of([&] { g.run("krea2/image.generate", image_options(1)); }).code(), std::string("MODEL_UNAVAILABLE"));
}

TEST("device selects the index of a device of the backend", "server") {
  support::Fake fake;
  auto first = fake.options();
  first.device = 0;
  ggen::GGen::open(first).close();
  auto second = fake.options();
  second.device = 1;
  auto error = error_of([&] { ggen::GGen::open(second); });
  CHECK(std::string(error.what()).find("unavailable device index") != std::string::npos);
}

TEST("options of a local session are refused with url, and api_key without it", "server") {
  support::Fake fake;
  ggen::Options relay;
  relay.binary_dir = fake.bin();
  relay.url = "http://127.0.0.1:1";
  relay.device = 1;
  relay.backend = "cpu";
  relay.model_dirs = {fake.models()};
  auto refused = error_of([&] { ggen::GGen::open(relay); });
  CHECK_EQ(refused.code(), std::string("INPUT_INVALID"));
  CHECK_EQ(refused.field().value_or(""), std::string("model_dirs"));
  CHECK_EQ(std::string(refused.what()), std::string("model_dirs, backend, device: only without url"));
  ggen::Options local;
  local.binary_dir = fake.bin();
  local.api_key = "secret";
  auto key = error_of([&] { ggen::GGen::open(local); });
  CHECK_EQ(key.code(), std::string("INPUT_INVALID"));
  CHECK_EQ(key.field().value_or(""), std::string("api_key"));
}

TEST("bundle takes binary_dir and backends together") {
  support::TempDir dir("bundle");
  ggen::BundleOptions only_dir;
  only_dir.binary_dir = dir.path();
  auto missing_backends = error_of([&] { ggen::GGen::bundle(only_dir); });
  CHECK_EQ(missing_backends.code(), std::string("INPUT_INVALID"));
  CHECK_EQ(missing_backends.field().value_or(""), std::string("backends"));
  ggen::BundleOptions only_backends;
  only_backends.backends = {"cpu"};
  auto missing_dir = error_of([&] { ggen::GGen::bundle(only_backends); });
  CHECK_EQ(missing_dir.code(), std::string("INPUT_INVALID"));
  CHECK_EQ(missing_dir.field().value_or(""), std::string("binary_dir"));
}

TEST("an unknown backend is refused", "server") {
  support::Fake fake;
  auto options = fake.options();
  options.backend = "opengl";
  auto error = error_of([&] { ggen::GGen::open(options); });
  CHECK_EQ(error.code(), std::string("INPUT_INVALID"));
  CHECK_EQ(error.field().value_or(""), std::string("backend"));
}

TEST("health reports the device and the loaded model, and fails once closed", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  auto idle = g.health();
  CHECK_EQ(idle.at("backend").get<std::string>(), std::string("cpu"));
  CHECK_EQ(idle.at("device").get<int>(), 0);
  CHECK(!idle.contains("loaded") || idle["loaded"].is_null());
  CHECK_EQ(g.backend(), std::string("cpu"));
  g.run("krea2/image.generate", image_options(1));
  CHECK_EQ(g.health().at("loaded").at("family").get<std::string>(), std::string("krea2"));
  g.close();
  error_of([&] { g.health(); });
}

TEST("fetch downloads the weights of a kind", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  g.fetch("krea2/image.generate");
  auto error = error_of([&] { g.fetch("nope"); });
  CHECK_EQ(error.code(), std::string("UNSUPPORTED"));
  CHECK_EQ(error.field().value_or(""), std::string("model.kind"));
}

TEST("a missing binary with download false is BINARY_UNAVAILABLE", "server") {
  for (const std::string backend : {"cpu", ""}) {
    support::TempDir empty("empty");
    ggen::Options options;
    options.binary_dir = empty.path();
    options.backend = backend;
    options.download = false;
    CHECK_EQ(error_of([&] { ggen::GGen::open(options); }).code(), std::string("BINARY_UNAVAILABLE"));
  }
}

#ifndef _WIN32
TEST("a stopped start ends the process", "posix") {
  support::TempDir dir("hung");
  auto exe = ggen::detail::executable(dir / ggen::server_version, "cpu");
  auto pid_file = dir / "pid";
  support::write_script(exe, "#!/bin/sh\n[ \"$1\" = --version ] && { echo \"ggen " + std::string(ggen::server_version) +
                                 "\"; exit; }\necho $$ > '" + pid_file.string() + "'\nexec sleep 30\n");
  std::stop_source stop;
  std::thread stopper([&] {
    std::this_thread::sleep_for(std::chrono::seconds(1));
    stop.request_stop();
  });
  ggen::Options options;
  options.binary_dir = dir.path();
  options.backend = "cpu";
  options.stop_token = stop.get_token();
  auto error = error_of([&] { ggen::GGen::open(options); });
  stopper.join();
  CHECK_EQ(error.code(), std::string("CANCELLED"));
  auto pid = std::stoi(support::read_file(pid_file));
  CHECK(::kill(pid, 0) != 0);
}

TEST("a stop request ends a binary that hangs while it is checked", "posix") {
  support::TempDir dir("hung-version");
  auto exe = ggen::detail::executable(dir / ggen::server_version, "cpu");
  auto pid_file = dir / "pid";
  support::write_script(exe, "#!/bin/sh\necho $$ > '" + pid_file.string() + "'\nexec sleep 30\n");
  std::stop_source stop;
  std::thread stopper([&] {
    std::this_thread::sleep_for(std::chrono::seconds(1));
    stop.request_stop();
  });
  ggen::Options options;
  options.binary_dir = dir.path();
  options.backend = "cpu";
  options.download = false;
  options.stop_token = stop.get_token();
  auto started = std::chrono::steady_clock::now();
  auto error = error_of([&] { ggen::GGen::open(options); });
  stopper.join();
  CHECK_EQ(error.code(), std::string("CANCELLED"));
  CHECK(std::chrono::steady_clock::now() - started < std::chrono::seconds(10));
  auto pid = std::stoi(support::read_file(pid_file));
  CHECK(::kill(pid, 0) != 0);
}

TEST("a save across file systems that fails keeps the output", "server", "posix") {
  fs::path shm = "/dev/shm";
  if (!fs::is_directory(shm)) SKIP("no /dev/shm");
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  auto result = g.run("krea2/image.generate", image_options(1));
  auto source = result.at("image").file();
  auto shm_id = ggen::detail::file_identity(shm);
  auto source_id = ggen::detail::file_identity(source);
  if (!shm_id || !source_id || shm_id->first == source_id->first) SKIP("/dev/shm is on the output's file system");
  support::TempDir dir("save");
  auto target = shm / ("ggen-save-" + dir.path().filename().string());
  fs::create_directory(target);
  struct Remove {
    fs::path path;
    ~Remove() { fs::remove_all(path); }
  } remove{target};
  fs::create_directory(target / "occupied");
  CHECK_THROWS(fs::filesystem_error, failed, result.at("image").save(target));
  CHECK(fs::file_size(result.at("image").file()) > 0);
  std::size_t entries = 0;
  for (const auto& e : fs::directory_iterator(target)) {
    (void)e;
    ++entries;
  }
  CHECK_EQ(entries, std::size_t{1});
}

TEST("a session replaced by move in its own callback ends", "server", "posix") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  auto old_pid = static_cast<pid_t>(g.pid());
  auto options = image_options(1);
  options.inputs["steps"] = 1000;
  options.on_progress = [&](const ggen::Progress& p) {
    if (p.status == "running" && g.pid() == old_pid) g = ggen::GGen::open(fake.options());
  };
  auto job = g.submit("krea2/image.generate", options);
  CHECK_THROWS(ggen::GGenError, ended, job.result());
  CHECK(g.run("krea2/image.generate", image_options(2)).contains("image"));
  bool gone = false;
  for (int i = 0; i < 500 && !gone; ++i) {
    gone = ::kill(old_pid, 0) != 0;
    if (!gone) std::this_thread::sleep_for(std::chrono::milliseconds(20));
  }
  CHECK(gone);
}
#endif

TEST("a binary_dir that is a file is BINARY_UNAVAILABLE", "server") {
  support::TempDir dir("file");
  support::write_file(dir / "file", "");
  ggen::Options options;
  options.binary_dir = dir / "file";
  options.backend = "cpu";
  CHECK_EQ(error_of([&] { ggen::GGen::open(options); }).code(), std::string("BINARY_UNAVAILABLE"));
}

#ifndef _WIN32
TEST("a session that fails to start reports its error", "server") {
  support::Fake fake;
  int s = ::socket(AF_INET, SOCK_STREAM, 0);
  sockaddr_in address{};
  address.sin_family = AF_INET;
  address.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
  ::bind(s, reinterpret_cast<sockaddr*>(&address), sizeof address);
  socklen_t length = sizeof address;
  ::getsockname(s, reinterpret_cast<sockaddr*>(&address), &length);
  ::close(s);
  ggen::Options options;
  options.binary_dir = fake.bin();
  options.url = "http://127.0.0.1:" + std::to_string(ntohs(address.sin_port));
  auto error = error_of([&] { ggen::GGen::open(options); });
  CHECK(!error.code().empty());
}
#endif

TEST("url relays jobs to a server with the API key", "server") {
  support::Fake fake;
  support::Server server({"--engine", "fake", "--model-dir", fake.models().string()}, {{"GGEN_API_KEY", "secret"}});
  auto url = "http://127.0.0.1:" + std::to_string(server.port());
  {
    ggen::Options options;
    options.binary_dir = fake.bin();
    options.url = url;
    options.api_key = "secret";
    options.download = false;
    auto g = ggen::GGen::open(options);
    CHECK_EQ(*g.run("krea2/image.generate", image_options(1)).at("image").height, 256);
    CHECK_EQ(g.health().at("loaded").at("family").get<std::string>(), std::string("krea2"));
  }
  ggen::Options wrong;
  wrong.binary_dir = fake.bin();
  wrong.url = url;
  wrong.api_key = "wrong";
  error_of([&] { ggen::GGen::open(wrong); });
}

TEST("serve starts a server that url relays to, and close ends it", "server") {
  support::Fake fake;
  ggen::ServeOptions options;
  options.binary_dir = fake.bin();
  options.model_dirs = {fake.models()};
  options.backend = "cpu";
  options.engine = "fake";
  options.host = "0.0.0.0";
  options.api_key = "secret";
  auto server = ggen::GGen::serve(options);
  CHECK_EQ(server.backend(), std::string("cpu"));
  CHECK_EQ(server.host(), std::string("0.0.0.0"));
  CHECK_EQ(server.url(), "http://127.0.0.1:" + std::to_string(server.port()));
  {
    ggen::Options relay;
    relay.binary_dir = fake.bin();
    relay.url = server.url();
    relay.api_key = "secret";
    relay.download = false;
    auto g = ggen::GGen::open(relay);
    CHECK_EQ(*g.run("krea2/image.generate", image_options(1)).at("image").height, 256);
  }
  server.close();
  server.wait();
#ifndef _WIN32
  CHECK(::kill(static_cast<pid_t>(server.pid()), 0) != 0);
#endif
}

TEST("the caller's GGEN_API_KEY is not passed on", "server") {
  support::Fake fake;
#ifdef _WIN32
  _putenv_s("GGEN_API_KEY", "secret");
#else
  ::setenv("GGEN_API_KEY", "secret", 1);
#endif
  ggen::ServeOptions options;
  options.binary_dir = fake.bin();
  options.model_dirs = {fake.models()};
  options.backend = "cpu";
  options.engine = "fake";
  ggen::Options relay;
  relay.binary_dir = fake.bin();
  {
    auto open = ggen::GGen::serve(options);
    relay.url = open.url();
    ggen::GGen::open(relay);
  }
  options.api_key = "secret";
  auto keyed = ggen::GGen::serve(options);
  relay.url = keyed.url();
  CHECK_THROWS(ggen::GGenError, refused, ggen::GGen::open(relay));
  CHECK_EQ(refused.code(), std::string("UNAUTHORIZED"));
#ifdef _WIN32
  _putenv_s("GGEN_API_KEY", "");
#else
  ::unsetenv("GGEN_API_KEY");
#endif
}

TEST("an empty API key starts no server", "server") {
  support::Fake fake;
  ggen::ServeOptions options;
  options.binary_dir = fake.bin();
  options.model_dirs = {fake.models()};
  options.backend = "cpu";
  options.engine = "fake";
  options.api_key = "";
  CHECK_THROWS(ggen::GGenError, refused, ggen::GGen::serve(options));
  CHECK_EQ(refused.code(), std::string("INPUT_INVALID"));
  CHECK_EQ(refused.field().value_or(""), std::string("api_key"));
}

TEST("a server that fails to start reports its error", "server") {
  support::Fake fake;
  ggen::ServeOptions options;
  options.binary_dir = fake.bin();
  options.backend = "cpu";
  options.engine = "fake";
  options.host = "localhost";
  auto error = error_of([&] { ggen::GGen::serve(options); });
  CHECK_EQ(error.code(), std::string("PROCESS_EXITED"));
  CHECK(error.process_stderr().find("localhost") != std::string::npos);
}

#ifndef _WIN32
TEST("a server whose first line is not the listening event is PROCESS_EXITED", "posix") {
  support::TempDir dir("null");
  support::write_script(ggen::detail::executable(dir / ggen::server_version, "cpu"),
                        "#!/bin/sh\n[ \"$1\" = --version ] && { echo \"ggen " + std::string(ggen::server_version) +
                            "\"; exit; }\necho null\nexec sleep 60\n");
  ggen::ServeOptions options;
  options.binary_dir = dir.path();
  options.backend = "cpu";
  CHECK_EQ(error_of([&] { ggen::GGen::serve(options); }).code(), std::string("PROCESS_EXITED"));
}

TEST("a server that exits on its own fails wait", "server", "posix") {
  support::Fake fake;
  ggen::ServeOptions options;
  options.binary_dir = fake.bin();
  options.model_dirs = {fake.models()};
  options.backend = "cpu";
  options.engine = "fake";
  auto server = ggen::GGen::serve(options);
  ::kill(static_cast<pid_t>(server.pid()), SIGKILL);
  CHECK_EQ(error_of([&] { server.wait(); }).code(), std::string("PROCESS_EXITED"));
}

TEST("a cancel of an ended job does not reach a later job of its ID", "posix") {
  support::TempDir dir("cancel");
  support::write_script(ggen::detail::executable(dir / ggen::server_version, "cpu"),
                        "#!/bin/sh\n[ \"$1\" = --version ] && { echo \"ggen " + std::string(ggen::server_version) +
                            "\"; exit; }\n" + R"(d=$(dirname "$0")/../../..
echo '{"type":"ready","health":{"backend":"cpu"}}'
read -r first
i=0; until [ -e "$d/fail" ] || [ $i -ge 1000 ]; do sleep 0.01; i=$((i+1)); done
echo '{"type":"failed","id":"same","error":{"code":"INTERNAL","message":"x"},"log":[]}'
i=0; until [ -e "$d/read" ] || [ $i -ge 1000 ]; do sleep 0.01; i=$((i+1)); done
exec cat >"$d/stdin.log"
)");
  ggen::Options options;
  options.binary_dir = dir.path();
  options.backend = "cpu";
  options.download = false;
  auto g = ggen::GGen::open(options);
  auto with_id = [](const std::string& id) {
    auto o = rain();
    o.id = id;
    return o;
  };
  auto ended = g.submit("stable_audio/audio.generate", with_id("same"));
  auto blocking = with_id("blocking");
  blocking.inputs["prompt"] = std::string(1 << 20, 'x');
  auto blocked = g.submit("stable_audio/audio.generate", blocking);
  ended.cancel();
  support::write_file(dir / "fail", "");
  CHECK_EQ(error_of([&] { ended.result(); }).code(), std::string("INTERNAL"));
  auto later = g.submit("stable_audio/audio.generate", with_id("same"));
  support::write_file(dir / "read", "");
  g.close();
  CHECK_EQ(error_of([&] { later.result(); }).code(), std::string("CANCELLED"));
  CHECK_EQ(error_of([&] { blocked.result(); }).code(), std::string("CANCELLED"));
  auto written = support::read_file(dir / "stdin.log");
  CHECK(written.find(R"("type":"cancel")") == std::string::npos);
  CHECK(written.find(R"("id":"same")") != std::string::npos);
}

TEST("an event of the wrong types fails what waits for it", "posix") {
  auto options_of = [](const support::TempDir& dir, const std::string& body) {
    support::write_script(ggen::detail::executable(dir / ggen::server_version, "cpu"),
                          "#!/bin/sh\n[ \"$1\" = --version ] && { echo \"ggen " + std::string(ggen::server_version) +
                              "\"; exit; }\n" + body);
    ggen::Options options;
    options.binary_dir = dir.path();
    options.backend = "cpu";
    options.download = false;
    return options;
  };
  for (const std::string ready : {R"({"type":1})", R"({"type":"ready","health":{"backend":1}})"}) {
    support::TempDir dir("ready");
    auto options = options_of(dir, "echo '" + ready + "'\nexec cat >/dev/null\n");
    CHECK_EQ(error_of([&] { ggen::GGen::open(options); }).code(), std::string("INTERNAL"));
  }
  support::TempDir dir("job");
  auto g = ggen::GGen::open(options_of(dir, R"sh(echo '{"type":"ready","health":{"backend":"cpu"}}'
while read -r line; do
  case "$line" in
    '{"id":"status",'*'"type":"submit"}') echo '{"type":"status","id":"status","status":1}' ;;
    '{"id":"release",'*) echo '{"type":"cancelled","id":"status"}'; echo '{"type":"cancelled","id":"release"}' ;;
    '{"id":"log",'*) echo '{"type":"failed","id":"log","log":[1]}' ;;
  esac
done
)sh"));
  auto with_id = [](const std::string& id) {
    auto options = rain();
    options.id = id;
    options.on_progress = [](const ggen::Progress&) {};
    return options;
  };
  auto run = [&](const std::string& id) {
    return error_of([&] { g.run("stable_audio/audio.generate", with_id(id)); }).code();
  };
  auto job = g.submit("stable_audio/audio.generate", with_id("status"));
  CHECK_EQ(error_of([&] { job.result(); }).code(), std::string("INTERNAL"));
  CHECK_EQ(error_of([&] { g.submit("stable_audio/audio.generate", with_id("status")); }).code(),
           std::string("JOB_CONFLICT"));
  CHECK_EQ(run("release"), std::string("CANCELLED"));
  CHECK_EQ(run("status"), std::string("INTERNAL"));
  CHECK_EQ(run("log"), std::string("INTERNAL"));
  g.close();
}
#endif

TEST("an unknown kind is rejected", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  CHECK(!error_of([&] { g.run("constructor", image_options(1)); }).code().empty());
}

TEST("a save that fails leaves the target alone", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  auto result = g.run("krea2/image.generate", image_options(1));
  g.close();
  auto target = fake.out() / "teapot.png";
  support::write_file(target, "kept");
  CHECK_THROWS(fs::filesystem_error, failed, result.at("image").save(target));
  CHECK_EQ(support::read_file(target), std::string("kept"));
  std::vector<fs::path> files;
  for (const auto& e : fs::directory_iterator(fake.out())) files.push_back(e.path());
  CHECK(files == std::vector<fs::path>{target});
}

TEST("an output saved over by another session has no path", "server") {
  support::Fake fake;
  auto first = ggen::GGen::open(fake.options());
  auto second = ggen::GGen::open(fake.options());
  auto target = fake.out() / "teapot.png";
  auto a = first.run("krea2/image.generate", image_options(1));
  a.at("image").save(target);
  auto b = second.run("krea2/image.generate", image_options(2));
  b.at("image").save(target);
  CHECK_THROWS(fs::filesystem_error, gone, a.at("image").file());
  CHECK_EQ(b.at("image").file(), target);
}

TEST("a moved-from session is empty and the moved-to one runs", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  auto moved = std::move(g);
  CHECK(moved.run("krea2/image.generate", image_options(1)).contains("image"));
  g = std::move(moved);
  CHECK(g.run("krea2/image.generate", image_options(1)).contains("image"));
}

#ifndef _WIN32
TEST("closed sessions leave no pipes open", "server") {
  support::Fake fake;
  ggen::GGen::open(fake.options()).close();
  auto before = open_descriptors();
  for (int i = 0; i < 3; ++i) {
    auto g = ggen::GGen::open(fake.options());
    g.run("krea2/image.generate", image_options(i));
    g.close();
  }
  CHECK_EQ(open_descriptors(), before);
}

TEST("a session open while a forked child lives ends at close", "server") {
  support::Fake fake;
  auto g = ggen::GGen::open(fake.options());
  pid_t child = ::fork();
  if (child == 0) {
    ::sleep(30);
    ::_exit(0);
  }
  auto closed = std::async(std::launch::async, [&] { g.close(); });
  bool ended = closed.wait_for(std::chrono::seconds(10)) == std::future_status::ready;
  ::kill(child, SIGKILL);
  ::waitpid(child, nullptr, 0);
  closed.wait();
  CHECK(ended);
}
#endif
