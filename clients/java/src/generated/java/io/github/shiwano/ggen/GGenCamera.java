// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * The camera that a frame of a video was taken with.
 *
 * @param intrinsics The 3×3 camera matrix in pixels, row by row, with the center of the top-left
 *     pixel at (0.5, 0.5).
 * @param extrinsics The 3×4 matrix [R | t], row by row: the point p of the world is at R p + t from
 *     the camera, X to the right, Y down and Z forward.
 */
public record GGenCamera(List<List<Double>> intrinsics, List<List<Double>> extrinsics) {}
