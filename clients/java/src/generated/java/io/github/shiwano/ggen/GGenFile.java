// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;

/**
 * An output file. It is removed after {@link GGenOptions#outputTtl} or at {@link GGen#close} unless
 * saved.
 */
public abstract sealed class GGenFile extends OutputFile
    permits GGenAudio,
        GGenBeats,
        GGenCameras,
        GGenCaption,
        GGenClasses,
        GGenDetections,
        GGenEmbedding,
        GGenFaces,
        GGenImage,
        GGenIntrinsics,
        GGenPoses,
        GGenRaster,
        GGenShots,
        GGenTracks,
        GGenTrajectories,
        GGenTranscript,
        GGenVideo {
  GGenFile(JsonNode o, Moves moves) {
    super(o, moves);
  }
}
