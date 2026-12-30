// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * The contents of a {@link GGenIntrinsics}.
 *
 * @param matrix The 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel
 *     at (0.5, 0.5).
 */
public record GGenIntrinsicsContent(List<List<Double>> matrix) {}
