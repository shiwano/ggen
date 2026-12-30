// Generated from openapi.json by scripts/generate.cpp.
// clang-format off
#include "support.hpp"

namespace support {

ggen::json metadata(const ggen::Output& output) {
  ggen::json m{{"type", output.type}, {"mediaType", output.media_type}};
  if (output.sample_rate) m["sampleRate"] = *output.sample_rate;
  if (output.channels) m["channels"] = *output.channels;
  if (output.width) m["width"] = *output.width;
  if (output.height) m["height"] = *output.height;
  if (output.count) m["count"] = *output.count;
  if (output.fps) m["fps"] = *output.fps;
  if (output.dtype) m["dtype"] = *output.dtype;
  if (output.byte_order) m["byteOrder"] = *output.byte_order;
  if (output.layout) m["layout"] = *output.layout;
  if (output.audio) m["audio"] = *output.audio;
  return m;
}

ggen::json read_contents(const ggen::Output& output) {
  if (output.type == "beats") return output.read_beats();
  if (output.type == "cameras") return output.read_cameras();
  if (output.type == "caption") return output.read_caption();
  if (output.type == "classes") return output.read_classes();
  if (output.type == "detections") return output.read_detections();
  if (output.type == "embedding") return output.read_embedding();
  if (output.type == "faces") return output.read_faces();
  if (output.type == "intrinsics") return output.read_intrinsics();
  if (output.type == "poses") return output.read_poses();
  if (output.type == "shots") return output.read_shots();
  if (output.type == "tracks") return output.read_tracks();
  if (output.type == "trajectories") return output.read_trajectories();
  if (output.type == "transcript") return output.read_transcript();
  throw std::runtime_error(output.type + " has no contents to read");
}

}  // namespace support
