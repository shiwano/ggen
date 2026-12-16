// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * An input video: a WebM file, or frames at a frame rate with an optional audio file. {@link
 * GGenInputs#video} and {@link GGenInputs#frames} make one.
 *
 * @param path the path of a WebM file
 * @param upload the uploaded WebM file, {@code sha256:<hex>}
 * @param frames the frames
 * @param fps the frame rate of the frames
 * @param audio the audio of the frames, or null
 */
public record GGenVideoInput(
    String path, String upload, List<GGenMedia> frames, Double fps, GGenMedia audio) {}
