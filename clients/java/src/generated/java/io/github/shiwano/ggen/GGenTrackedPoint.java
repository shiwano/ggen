// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * Where a point is in a frame of a video.
 *
 * @param x In pixels from the left edge of the frame, which it can lie outside of.
 * @param y In pixels from the top edge of the frame, which it can lie outside of.
 * @param visible Whether the point is in sight. Where it is not, its place is a guess.
 */
public record GGenTrackedPoint(double x, double y, boolean visible) {}
