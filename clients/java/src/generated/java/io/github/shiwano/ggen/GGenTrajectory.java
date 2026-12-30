// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * Where a point goes through a video.
 *
 * @param positions One for each frame.
 */
public record GGenTrajectory(List<GGenTrackedPoint> positions) {}
