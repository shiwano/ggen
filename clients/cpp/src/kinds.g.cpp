// Generated from openapi.json by scripts/generate.cpp.
// clang-format off
#include "session.hpp"

namespace ggen {

void to_json(json& j, const Beats& value) {
  j = json::object();
  j["beats"] = value.beats;
  j["downbeats"] = value.downbeats;
}

void from_json(const json& j, Beats& value) {
  value.beats = j.at("beats").get<std::vector<double>>();
  value.downbeats = j.at("downbeats").get<std::vector<double>>();
}

void to_json(json& j, const Camera& value) {
  j = json::object();
  j["intrinsics"] = value.intrinsics;
  j["extrinsics"] = value.extrinsics;
}

void from_json(const json& j, Camera& value) {
  value.intrinsics = j.at("intrinsics").get<std::array<std::array<double, 3>, 3>>();
  value.extrinsics = j.at("extrinsics").get<std::array<std::array<double, 4>, 3>>();
}

void to_json(json& j, const Cameras& value) {
  j = json::object();
  j["fps"] = value.fps;
  j["cameras"] = value.cameras;
}

void from_json(const json& j, Cameras& value) {
  value.fps = j.at("fps").get<double>();
  value.cameras = j.at("cameras").get<std::vector<Camera>>();
}

void to_json(json& j, const Caption& value) {
  j = json::object();
  j["text"] = value.text;
}

void from_json(const json& j, Caption& value) {
  value.text = j.at("text").get<std::string>();
}

void to_json(json& j, const ClassScore& value) {
  j = json::object();
  j["label"] = value.label;
  j["score"] = value.score;
}

void from_json(const json& j, ClassScore& value) {
  value.label = j.at("label").get<std::string>();
  value.score = j.at("score").get<double>();
}

void to_json(json& j, const Classes& value) {
  j = json::object();
  j["classes"] = value.classes;
}

void from_json(const json& j, Classes& value) {
  value.classes = j.at("classes").get<std::vector<ClassScore>>();
}

void to_json(json& j, const Box& value) {
  j = json::object();
  j["x0"] = value.x0;
  j["y0"] = value.y0;
  j["x1"] = value.x1;
  j["y1"] = value.y1;
}

void from_json(const json& j, Box& value) {
  value.x0 = j.at("x0").get<int>();
  value.y0 = j.at("y0").get<int>();
  value.x1 = j.at("x1").get<int>();
  value.y1 = j.at("y1").get<int>();
}

void to_json(json& j, const Detection& value) {
  j = json::object();
  j["box"] = value.box;
  j["label"] = value.label;
  j["score"] = value.score;
}

void from_json(const json& j, Detection& value) {
  value.box = j.at("box").get<Box>();
  value.label = j.at("label").get<std::string>();
  value.score = j.at("score").get<double>();
}

void to_json(json& j, const Detections& value) {
  j = json::object();
  j["detections"] = value.detections;
}

void from_json(const json& j, Detections& value) {
  value.detections = j.at("detections").get<std::vector<Detection>>();
}

void to_json(json& j, const Embedding& value) {
  j = json::object();
  j["vector"] = value.vector;
}

void from_json(const json& j, Embedding& value) {
  value.vector = j.at("vector").get<std::vector<double>>();
}

void to_json(json& j, const Landmark& value) {
  j = json::object();
  j["x"] = value.x;
  j["y"] = value.y;
}

void from_json(const json& j, Landmark& value) {
  value.x = j.at("x").get<double>();
  value.y = j.at("y").get<double>();
}

void to_json(json& j, const Face& value) {
  j = json::object();
  j["box"] = value.box;
  j["landmarks"] = value.landmarks;
  j["score"] = value.score;
}

void from_json(const json& j, Face& value) {
  value.box = j.at("box").get<Box>();
  value.landmarks = j.at("landmarks").get<std::vector<Landmark>>();
  value.score = j.at("score").get<double>();
}

void to_json(json& j, const Faces& value) {
  j = json::object();
  j["faces"] = value.faces;
}

void from_json(const json& j, Faces& value) {
  value.faces = j.at("faces").get<std::vector<Face>>();
}

void to_json(json& j, const Intrinsics& value) {
  j = json::object();
  j["matrix"] = value.matrix;
}

void from_json(const json& j, Intrinsics& value) {
  value.matrix = j.at("matrix").get<std::array<std::array<double, 3>, 3>>();
}

void to_json(json& j, const Keypoint& value) {
  j = json::object();
  j["x"] = value.x;
  j["y"] = value.y;
  j["score"] = value.score;
}

void from_json(const json& j, Keypoint& value) {
  value.x = j.at("x").get<double>();
  value.y = j.at("y").get<double>();
  value.score = j.at("score").get<double>();
}

void to_json(json& j, const Pose& value) {
  j = json::object();
  j["keypoints"] = value.keypoints;
}

void from_json(const json& j, Pose& value) {
  value.keypoints = j.at("keypoints").get<std::vector<Keypoint>>();
}

void to_json(json& j, const Poses& value) {
  j = json::object();
  j["poses"] = value.poses;
}

void from_json(const json& j, Poses& value) {
  value.poses = j.at("poses").get<std::vector<Pose>>();
}

void to_json(json& j, const Shot& value) {
  j = json::object();
  j["start"] = value.start;
  j["end"] = value.end;
}

void from_json(const json& j, Shot& value) {
  value.start = j.at("start").get<int>();
  value.end = j.at("end").get<int>();
}

void to_json(json& j, const Shots& value) {
  j = json::object();
  j["fps"] = value.fps;
  j["shots"] = value.shots;
}

void from_json(const json& j, Shots& value) {
  value.fps = j.at("fps").get<double>();
  value.shots = j.at("shots").get<std::vector<Shot>>();
}

void to_json(json& j, const TrackedBox& value) {
  j = json::object();
  j["frame"] = value.frame;
  j["score"] = value.score;
  j["box"] = value.box;
}

void from_json(const json& j, TrackedBox& value) {
  value.frame = j.at("frame").get<int>();
  value.score = j.at("score").get<double>();
  value.box = j.at("box").get<Box>();
}

void to_json(json& j, const ObjectTrack& value) {
  j = json::object();
  j["id"] = value.id;
  j["label"] = value.label;
  j["boxes"] = value.boxes;
}

void from_json(const json& j, ObjectTrack& value) {
  value.id = j.at("id").get<int>();
  value.label = j.at("label").get<std::string>();
  value.boxes = j.at("boxes").get<std::vector<TrackedBox>>();
}

void to_json(json& j, const Tracks& value) {
  j = json::object();
  j["fps"] = value.fps;
  j["tracks"] = value.tracks;
}

void from_json(const json& j, Tracks& value) {
  value.fps = j.at("fps").get<double>();
  value.tracks = j.at("tracks").get<std::vector<ObjectTrack>>();
}

void to_json(json& j, const TrackedPoint& value) {
  j = json::object();
  j["x"] = value.x;
  j["y"] = value.y;
  j["visible"] = value.visible;
}

void from_json(const json& j, TrackedPoint& value) {
  value.x = j.at("x").get<double>();
  value.y = j.at("y").get<double>();
  value.visible = j.at("visible").get<bool>();
}

void to_json(json& j, const Trajectory& value) {
  j = json::object();
  j["positions"] = value.positions;
}

void from_json(const json& j, Trajectory& value) {
  value.positions = j.at("positions").get<std::vector<TrackedPoint>>();
}

void to_json(json& j, const Trajectories& value) {
  j = json::object();
  j["fps"] = value.fps;
  j["trajectories"] = value.trajectories;
}

void from_json(const json& j, Trajectories& value) {
  value.fps = j.at("fps").get<double>();
  value.trajectories = j.at("trajectories").get<std::vector<Trajectory>>();
}

void to_json(json& j, const TranscriptSpan& value) {
  j = json::object();
  j["text"] = value.text;
  j["start"] = value.start;
  j["end"] = value.end;
  j["speaker"] = nullptr;
  if (value.speaker) j["speaker"] = *value.speaker;
}

void from_json(const json& j, TranscriptSpan& value) {
  value.text = j.at("text").get<std::string>();
  value.start = j.at("start").get<double>();
  value.end = j.at("end").get<double>();
  value.speaker = j.at("speaker").is_null() ? std::nullopt : std::optional(j.at("speaker").get<std::string>());
}

void to_json(json& j, const Transcript& value) {
  j = json::object();
  j["text"] = value.text;
  j["language"] = nullptr;
  if (value.language) j["language"] = *value.language;
  j["spans"] = value.spans;
}

void from_json(const json& j, Transcript& value) {
  value.text = j.at("text").get<std::string>();
  value.language = j.at("language").is_null() ? std::nullopt : std::optional(j.at("language").get<std::string>());
  value.spans = j.at("spans").get<std::vector<TranscriptSpan>>();
}

void to_json(json& j, const AudioTrack& value) {
  j = json::object();
  j["sampleRate"] = value.sample_rate;
  j["channels"] = value.channels;
}

void from_json(const json& j, AudioTrack& value) {
  value.sample_rate = j.at("sampleRate").get<int>();
  value.channels = j.at("channels").get<int>();
}

Beats OutputContents::read_beats() const {
  return detail::read_output(*this, "beats", "not beats").get<Beats>();
}

Cameras OutputContents::read_cameras() const {
  return detail::read_output(*this, "cameras", "not cameras").get<Cameras>();
}

Caption OutputContents::read_caption() const {
  return detail::read_output(*this, "caption", "not caption").get<Caption>();
}

Classes OutputContents::read_classes() const {
  return detail::read_output(*this, "classes", "not classes").get<Classes>();
}

Detections OutputContents::read_detections() const {
  return detail::read_output(*this, "detections", "not detections").get<Detections>();
}

Embedding OutputContents::read_embedding() const {
  return detail::read_output(*this, "embedding", "not an embedding").get<Embedding>();
}

Faces OutputContents::read_faces() const {
  return detail::read_output(*this, "faces", "not faces").get<Faces>();
}

Intrinsics OutputContents::read_intrinsics() const {
  return detail::read_output(*this, "intrinsics", "not intrinsics").get<Intrinsics>();
}

Poses OutputContents::read_poses() const {
  return detail::read_output(*this, "poses", "not poses").get<Poses>();
}

Shots OutputContents::read_shots() const {
  return detail::read_output(*this, "shots", "not shots").get<Shots>();
}

Tracks OutputContents::read_tracks() const {
  return detail::read_output(*this, "tracks", "not tracks").get<Tracks>();
}

Trajectories OutputContents::read_trajectories() const {
  return detail::read_output(*this, "trajectories", "not trajectories").get<Trajectories>();
}

Transcript OutputContents::read_transcript() const {
  return detail::read_output(*this, "transcript", "not a transcript").get<Transcript>();
}

namespace detail {

void read_contents(const json& output, OutputContents& contents) {
  contents.sample_rate = optional_of<int>(output, "sampleRate");
  contents.channels = optional_of<int>(output, "channels");
  contents.width = optional_of<int>(output, "width");
  contents.height = optional_of<int>(output, "height");
  contents.count = optional_of<int>(output, "count");
  contents.fps = optional_of<double>(output, "fps");
  contents.dtype = optional_of<std::string>(output, "dtype");
  contents.byte_order = optional_of<std::string>(output, "byteOrder");
  contents.layout = optional_of<std::string>(output, "layout");
  contents.audio = optional_of<AudioTrack>(output, "audio");
}

namespace {

const std::map<std::string, std::vector<std::string>, std::less<>> MEDIA_INPUTS{
    {"ace_step/audio.generate", {}},
    {"anima/image.generate", {}},
    {"anyline/image.lineart", {"images"}},
    {"beat_this/audio.beats", {"audios"}},
    {"ben2/image.matte", {"images"}},
    {"birefnet/image.matte", {"images"}},
    {"birefnet:matting/image.matte", {"images"}},
    {"bs_roformer/audio.separate", {"audios"}},
    {"chatterbox/audio.revoice", {"audios", "references"}},
    {"chatterbox/audio.speech", {"references"}},
    {"cohere_asr2/audio.transcribe", {"audios"}},
    {"cosyvoice3/audio.revoice", {"audios", "references"}},
    {"cosyvoice3/audio.speech", {"references"}},
    {"cotracker3/video.track", {"videos"}},
    {"ddcolor/image.colorize", {"images"}},
    {"depth_anything3/image.geometry", {"images"}},
    {"depth_anything3:video/video.geometry", {"videos"}},
    {"dinov2/image.embed", {"images"}},
    {"dwpose/image.pose", {"images"}},
    {"fgt/video.inpaint", {"masks", "videos"}},
    {"fibo2/image.edit", {"images"}},
    {"fibo2/image.generate", {}},
    {"fish_drama3/audio.speech", {"previousTakes", "references"}},
    {"flux3/image.edit", {"images"}},
    {"flux3/image.generate", {}},
    {"git/image.caption", {"images"}},
    {"git:vatex/video.caption", {"videos"}},
    {"htdemucs/audio.separate", {"audios"}},
    {"ideogram4/image.generate", {}},
    {"irodori_tts/audio.speech", {"references"}},
    {"kandinsky_imagesr/image.upscale", {"images"}},
    {"krea2/image.generate", {}},
    {"lama/image.inpaint", {"images", "masks"}},
    {"ltx2/video.generate", {"images"}},
    {"ltx2:base/video.generate", {"images"}},
    {"meanvc2/audio.revoice", {"audios", "references"}},
    {"minimax_h3/video.generate", {"images"}},
    {"minimax_h3:base/video.generate", {"images"}},
    {"minimax_h3:ref2va/video.generate", {"audios", "guideAudios", "guideImages", "images", "videos"}},
    {"minimax_h3:ref2va_base/video.generate", {"audios", "guideAudios", "guideImages", "images", "videos"}},
    {"minimax_h3_image/image.edit", {"images"}},
    {"minimax_music3/audio.generate", {}},
    {"moge2/image.geometry", {"images"}},
    {"moge3/image.geometry", {"images"}},
    {"moss_image/image.generate", {}},
    {"moss_soundeffect/audio.generate", {}},
    {"moss_transcribe_diarize/audio.transcribe", {"audios"}},
    {"nafnet/image.enhance", {"images"}},
    {"nafnet:deblur/image.enhance", {"images"}},
    {"qwen3_asr/audio.transcribe", {"audios"}},
    {"qwen3_tts/audio.speech", {"references"}},
    {"qwen3_tts:voicedesign/audio.speech", {}},
    {"qwen_image2_1/image.edit", {"images"}},
    {"qwen_image2_1/image.generate", {}},
    {"real_cugan/image.upscale", {"images"}},
    {"realesrgan/image.upscale", {"images"}},
    {"realesrgan:animevideov3/image.upscale", {"images"}},
    {"relay_vsr/video.upscale", {"videos"}},
    {"rf_detr/image.detect", {"images"}},
    {"rf_detr/video.track", {"videos"}},
    {"rife/video.interpolate", {"videos"}},
    {"rtmw/image.pose", {"images"}},
    {"sam/image.segment", {"images"}},
    {"sam2_1/image.segment", {"images"}},
    {"sam2_1/video.segment", {"videos"}},
    {"sam3/image.segment", {"images"}},
    {"sam3_1/image.segment", {"images"}},
    {"sam3_1/video.segment", {"videos"}},
    {"seedvr2/video.upscale", {"videos"}},
    {"sidon/audio.enhance", {"audios"}},
    {"siglip2/image.embed", {"images"}},
    {"siglip2/text.embed", {}},
    {"stable_audio/audio.generate", {}},
    {"transnet2/video.shots", {"videos"}},
    {"video_depth_anything/video.geometry", {"videos"}},
    {"video_depth_anything:metric/video.geometry", {"videos"}},
    {"videomae/video.classify", {"videos"}},
    {"videoprism/text.embed", {}},
    {"videoprism/video.embed", {"videos"}},
    {"vitmatte/image.matte", {"images", "masks"}},
    {"voice_isolator/audio.enhance", {"audios"}},
    {"voxcpm2/audio.speech", {"references"}},
    {"yue2/audio.generate", {}},
    {"yunet/image.detect", {"images"}},
    {"z_image/image.generate", {}},
    {"zonos2/audio.speech", {"references"}},
    {"zonos3/audio.speech", {"references"}},
};

}  // namespace

const std::vector<std::string>* media_inputs(std::string_view kind) {
  auto found = MEDIA_INPUTS.find(kind);
  return found == MEDIA_INPUTS.end() ? nullptr : &found->second;
}

}  // namespace detail

}  // namespace ggen
