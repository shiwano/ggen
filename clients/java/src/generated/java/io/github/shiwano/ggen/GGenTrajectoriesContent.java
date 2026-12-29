// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * The contents of a {@link GGenTrajectories}.
 *
 * @param fps the frame rate of the video
 * @param trajectories one for each point given, in its order
 */
public record GGenTrajectoriesContent(double fps, List<GGenTrajectory> trajectories) {}
