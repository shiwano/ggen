// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * The contents of a {@link GGenCameras}.
 *
 * @param fps the frame rate of the video
 * @param cameras one for each frame
 */
public record GGenCamerasContent(double fps, List<GGenCamera> cameras) {}
