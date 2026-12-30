// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * The contents of a {@link GGenTrajectories}.
 *
 * @param fps The frame rate of the video.
 * @param trajectories One for each of {@code points}, in its order.
 */
public record GGenTrajectoriesContent(double fps, List<GGenTrajectory> trajectories) {}
