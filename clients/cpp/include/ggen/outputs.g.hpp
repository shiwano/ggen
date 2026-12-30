// Generated from openapi.json by scripts/generate.cpp.
// clang-format off
#pragma once

#include <array>
#include <cstdint>
#include <nlohmann/json.hpp>
#include <optional>
#include <string>
#include <vector>

namespace ggen {

using json = nlohmann::json;

// The contents of a `beats` output.
struct Beats {
  // Each beat's time in seconds from the start of the audio, in order.
  std::vector<double> beats;
  // The beats that start a bar, in order.
  std::vector<double> downbeats;

  bool operator==(const Beats&) const = default;
};

// The camera that a frame of a video was taken with.
struct Camera {
  // The 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5).
  std::array<std::array<double, 3>, 3> intrinsics{};
  // The 3×4 matrix [R | t], row by row: the point p of the world is at R p + t from the camera, X to the right, Y down
  // and Z forward.
  std::array<std::array<double, 4>, 3> extrinsics{};

  bool operator==(const Camera&) const = default;
};

// The contents of a `cameras` output.
struct Cameras {
  // The frame rate of the video.
  double fps = 0;
  // One for each frame.
  std::vector<Camera> cameras;

  bool operator==(const Cameras&) const = default;
};

// The contents of a `caption` output.
struct Caption {
  // What the image or video shows, in English.
  std::string text;

  bool operator==(const Caption&) const = default;
};

// How likely a class is.
struct ClassScore {
  // The name of the class.
  std::string label;
  // From 0 to 1. Those of all classes add up to 1.
  double score = 0;

  bool operator==(const ClassScore&) const = default;
};

// The contents of a `classes` output.
struct Classes {
  // Every class of the model, by descending score.
  std::vector<ClassScore> classes;

  bool operator==(const Classes&) const = default;
};

// The region [x0, x1) × [y0, y1) in an image, in pixels.
struct Box {
  int x0 = 0;
  int y0 = 0;
  int x1 = 0;
  int y1 = 0;

  bool operator==(const Box&) const = default;
};

// An object found in an image.
struct Detection {
  Box box;
  // The name of the object's class, or the prompt that names it.
  std::string label;
  // From 0 to 1.
  double score = 0;

  bool operator==(const Detection&) const = default;
};

// The contents of a `detections` output.
struct Detections {
  // The objects found, by descending score.
  std::vector<Detection> detections;

  bool operator==(const Detections&) const = default;
};

// The contents of a `embedding` output.
struct Embedding {
  // Unit length: the dot product of two vectors is their cosine similarity.
  std::vector<double> vector;

  bool operator==(const Embedding&) const = default;
};

// A point of a face.
struct Landmark {
  // In pixels from the left edge of the image, which it can lie outside of.
  double x = 0;
  // In pixels from the top edge of the image, which it can lie outside of.
  double y = 0;

  bool operator==(const Landmark&) const = default;
};

// A face found in an image.
struct Face {
  Box box;
  // The five of the face, in order: the subject's right eye, left eye, nose tip, right mouth corner and left mouth
  // corner.
  std::vector<Landmark> landmarks;
  // From 0 to 1.
  double score = 0;

  bool operator==(const Face&) const = default;
};

// The contents of a `faces` output.
struct Faces {
  // The faces found, by descending score.
  std::vector<Face> faces;

  bool operator==(const Faces&) const = default;
};

// The contents of a `intrinsics` output.
struct Intrinsics {
  // The 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5).
  std::array<std::array<double, 3>, 3> matrix{};

  bool operator==(const Intrinsics&) const = default;
};

// A point of a body.
struct Keypoint {
  // In pixels from the left edge of the image, which it can lie outside of.
  double x = 0;
  // In pixels from the top edge of the image, which it can lie outside of.
  double y = 0;
  // How sure the model is of the point. At 0 or below, `x` and `y` have no meaning.
  double score = 0;

  bool operator==(const Keypoint&) const = default;
};

// A person in an image.
struct Pose {
  // The 133 keypoints of COCO-WholeBody in its order: 17 of the body from the nose down, 6 of the feet, 68 of the face,
  // 21 of the left hand and 21 of the right.
  std::vector<Keypoint> keypoints;

  bool operator==(const Pose&) const = default;
};

// The contents of a `poses` output.
struct Poses {
  // The people, in the order of `boxes`.
  std::vector<Pose> poses;

  bool operator==(const Poses&) const = default;
};

// The frames [start, end) of a video.
struct Shot {
  int start = 0;
  int end = 0;

  bool operator==(const Shot&) const = default;
};

// The contents of a `shots` output.
struct Shots {
  // The frame rate of the video.
  double fps = 0;
  // The shots, in order.
  std::vector<Shot> shots;

  bool operator==(const Shots&) const = default;
};

// Where an object is in a frame of a video.
struct TrackedBox {
  // 0-based.
  int frame = 0;
  // From 0 to 1.
  double score = 0;
  Box box;

  bool operator==(const TrackedBox&) const = default;
};

// An object followed through a video.
struct ObjectTrack {
  int id = 0;
  // The name of the object's class, or the prompt that names it.
  std::string label;
  // Where the object is, by frame.
  std::vector<TrackedBox> boxes;

  bool operator==(const ObjectTrack&) const = default;
};

// The contents of a `tracks` output.
struct Tracks {
  // The frame rate of the video.
  double fps = 0;
  // The objects, by `id`.
  std::vector<ObjectTrack> tracks;

  bool operator==(const Tracks&) const = default;
};

// Where a point is in a frame of a video.
struct TrackedPoint {
  // In pixels from the left edge of the frame, which it can lie outside of.
  double x = 0;
  // In pixels from the top edge of the frame, which it can lie outside of.
  double y = 0;
  // Whether the point is in sight. Where it is not, its place is a guess.
  bool visible = false;

  bool operator==(const TrackedPoint&) const = default;
};

// Where a point goes through a video.
struct Trajectory {
  // One for each frame.
  std::vector<TrackedPoint> positions;

  bool operator==(const Trajectory&) const = default;
};

// The contents of a `trajectories` output.
struct Trajectories {
  // The frame rate of the video.
  double fps = 0;
  // One for each of `points`, in its order.
  std::vector<Trajectory> trajectories;

  bool operator==(const Trajectories&) const = default;
};

// A part of a transcript: a word, a character, a tokenizer piece or a speaker's turn by the family and the language.
struct TranscriptSpan {
  std::string text;
  // Seconds from the start of the audio.
  double start = 0;
  // Seconds from the start of the audio.
  double end = 0;
  // The speaker's label, null when the family does not tell speakers apart.
  std::optional<std::string> speaker;

  bool operator==(const TranscriptSpan&) const = default;
};

// The contents of a `transcript` output.
struct Transcript {
  std::string text;
  // The language's code, null when no speech was heard or the family did not identify it.
  std::optional<std::string> language;
  // The transcript's parts in order, each a word, a character, a tokenizer piece or a speaker's turn by the family and
  // the language.
  std::vector<TranscriptSpan> spans;

  bool operator==(const Transcript&) const = default;
};

// The `audio` of an output.
struct AudioTrack {
  int sample_rate = 0;
  int channels = 0;

  bool operator==(const AudioTrack&) const = default;
};

void to_json(json& j, const Beats& value);
void from_json(const json& j, Beats& value);
void to_json(json& j, const Camera& value);
void from_json(const json& j, Camera& value);
void to_json(json& j, const Cameras& value);
void from_json(const json& j, Cameras& value);
void to_json(json& j, const Caption& value);
void from_json(const json& j, Caption& value);
void to_json(json& j, const ClassScore& value);
void from_json(const json& j, ClassScore& value);
void to_json(json& j, const Classes& value);
void from_json(const json& j, Classes& value);
void to_json(json& j, const Box& value);
void from_json(const json& j, Box& value);
void to_json(json& j, const Detection& value);
void from_json(const json& j, Detection& value);
void to_json(json& j, const Detections& value);
void from_json(const json& j, Detections& value);
void to_json(json& j, const Embedding& value);
void from_json(const json& j, Embedding& value);
void to_json(json& j, const Landmark& value);
void from_json(const json& j, Landmark& value);
void to_json(json& j, const Face& value);
void from_json(const json& j, Face& value);
void to_json(json& j, const Faces& value);
void from_json(const json& j, Faces& value);
void to_json(json& j, const Intrinsics& value);
void from_json(const json& j, Intrinsics& value);
void to_json(json& j, const Keypoint& value);
void from_json(const json& j, Keypoint& value);
void to_json(json& j, const Pose& value);
void from_json(const json& j, Pose& value);
void to_json(json& j, const Poses& value);
void from_json(const json& j, Poses& value);
void to_json(json& j, const Shot& value);
void from_json(const json& j, Shot& value);
void to_json(json& j, const Shots& value);
void from_json(const json& j, Shots& value);
void to_json(json& j, const TrackedBox& value);
void from_json(const json& j, TrackedBox& value);
void to_json(json& j, const ObjectTrack& value);
void from_json(const json& j, ObjectTrack& value);
void to_json(json& j, const Tracks& value);
void from_json(const json& j, Tracks& value);
void to_json(json& j, const TrackedPoint& value);
void from_json(const json& j, TrackedPoint& value);
void to_json(json& j, const Trajectory& value);
void from_json(const json& j, Trajectory& value);
void to_json(json& j, const Trajectories& value);
void from_json(const json& j, Trajectories& value);
void to_json(json& j, const TranscriptSpan& value);
void from_json(const json& j, TranscriptSpan& value);
void to_json(json& j, const Transcript& value);
void from_json(const json& j, Transcript& value);
void to_json(json& j, const AudioTrack& value);
void from_json(const json& j, AudioTrack& value);

// What an `Output` has by its `type`. `raster`: Float32 values without a header, `channels` per pixel, row by row from
// the top left; for video, frame after frame.
class OutputContents {
 public:
  // Of `audio`.
  std::optional<int> sample_rate;
  // Of `audio` and `raster`.
  std::optional<int> channels;
  // Of `image`, `images`, `raster` and `video`. For `images`: Shared by all items.
  std::optional<int> width;
  // Of `image`, `images`, `raster` and `video`. For `images`: Shared by all items.
  std::optional<int> height;
  // Of `images`, `raster` and `video`. For `raster`: The number of frames. Present for video. For `video`: Number of
  // frames.
  std::optional<int> count;
  // Of `images`, `raster` and `video`. For `images`: Present for all frames of a video. For `raster`: Present for
  // video.
  std::optional<double> fps;
  // Of `raster`. `float32`.
  std::optional<std::string> dtype;
  // Of `raster`. `little`.
  std::optional<std::string> byte_order;
  // Of `raster`. `hwc`.
  std::optional<std::string> layout;
  // Of `video`.
  std::optional<AudioTrack> audio;

  // Parses the file of an output of type `beats`.
  Beats read_beats() const;
  // Parses the file of an output of type `cameras`.
  Cameras read_cameras() const;
  // Parses the file of an output of type `caption`.
  Caption read_caption() const;
  // Parses the file of an output of type `classes`.
  Classes read_classes() const;
  // Parses the file of an output of type `detections`.
  Detections read_detections() const;
  // Parses the file of an output of type `embedding`.
  Embedding read_embedding() const;
  // Parses the file of an output of type `faces`.
  Faces read_faces() const;
  // Parses the file of an output of type `intrinsics`.
  Intrinsics read_intrinsics() const;
  // Parses the file of an output of type `poses`.
  Poses read_poses() const;
  // Parses the file of an output of type `shots`.
  Shots read_shots() const;
  // Parses the file of an output of type `tracks`.
  Tracks read_tracks() const;
  // Parses the file of an output of type `trajectories`.
  Trajectories read_trajectories() const;
  // Parses the file of an output of type `transcript`.
  Transcript read_transcript() const;

 private:
  friend class Output;
  OutputContents() = default;
  OutputContents(const OutputContents&) = default;
  OutputContents(OutputContents&&) = default;
  OutputContents& operator=(const OutputContents&) = default;
  OutputContents& operator=(OutputContents&&) = default;
};

}  // namespace ggen
