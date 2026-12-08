#include <iostream>
#include <sstream>

#include "support.hpp"
#include "test.hpp"

namespace fs = std::filesystem;

namespace {

// The C++ example of LIBRARY_API.md, with its files in `dir`.
void run_examples(ggen::Options options, const fs::path& dir, std::ostream& out) {
  auto at = [&](const char* name) { return (dir / name).string(); };

  // clang-format off
  auto g = ggen::GGen::open(options);

  auto teapot = g.generate("krea2/image.generate", {
      .inputs = {{"prompt", "A white ceramic teapot."}, {"width", 1280}, {"height", 720}},
      .params = {{"seed", 1234567}},
  });
  teapot.at("image").save(at("teapot.png"));

  auto speech = g.generate("qwen3_tts/audio.speech", {
      .inputs = {{"prompt", "How are you today?"}, {"audios", {at("voice.wav")}}, {"referenceText", "Good morning."}},
  });
  speech.at("audio").save(at("speech.wav"));

  std::stop_source stop;
  auto steam = g.generate("ltx2/video.generate", {
      .inputs = {{"prompt", "Steam rises from the spout."}, {"images", {at("teapot.png")}}, {"width", 768}, {"height", 448}},
      .on_progress = [&](const ggen::Progress& p) {
        out << p.status << " " << p.stage.value_or("") << " " << p.completed.value_or(0) << "/" << p.total.value_or(0)
            << "\n";
      },
      .stop_token = stop.get_token(),
  });
  // clang-format on
  steam.at("video").save(at("teapot.webm"));
}

}  // namespace

TEST("the LIBRARY_API.md examples run", "server") {
  support::Fake fake;
  fs::copy_file(support::media("voice.wav"), fake.out() / "voice.wav");
  std::ostringstream out;
  run_examples(fake.options(), fake.out(), out);
  for (const auto* name : {"teapot.png", "speech.wav", "teapot.webm"}) CHECK(fs::file_size(fake.out() / name) > 0);
  CHECK(out.str().find("running sample") != std::string::npos);
}
