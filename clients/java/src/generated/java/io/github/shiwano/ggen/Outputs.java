// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;

final class Outputs {
  private Outputs() {}

  /** The output {@code o} of {@code type}, or null for an unknown one. */
  static GGenOutput decode(String type, JsonNode o, Moves moves) {
    return switch (type) {
      case "audio" -> new GGenAudio(o, moves);
      case "beats" -> new GGenBeats(o, moves);
      case "cameras" -> new GGenCameras(o, moves);
      case "caption" -> new GGenCaption(o, moves);
      case "classes" -> new GGenClasses(o, moves);
      case "detections" -> new GGenDetections(o, moves);
      case "embedding" -> new GGenEmbedding(o, moves);
      case "faces" -> new GGenFaces(o, moves);
      case "image" -> new GGenImage(o, moves);
      case "images" -> new GGenImages(o, moves);
      case "intrinsics" -> new GGenIntrinsics(o, moves);
      case "poses" -> new GGenPoses(o, moves);
      case "raster" -> new GGenRaster(o, moves);
      case "shots" -> new GGenShots(o, moves);
      case "tracks" -> new GGenTracks(o, moves);
      case "trajectories" -> new GGenTrajectories(o, moves);
      case "transcript" -> new GGenTranscript(o, moves);
      case "video" -> new GGenVideo(o, moves);
      default -> null;
    };
  }
}
