// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * The contents of a {@link GGenShots}.
 *
 * @param fps the frame rate of the video
 * @param shots the shots, in order
 */
public record GGenShotsContent(double fps, List<GGenShot> shots) {}
