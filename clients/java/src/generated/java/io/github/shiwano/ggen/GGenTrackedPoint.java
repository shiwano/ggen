// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * Where a point is in a frame of a video.
 *
 * @param x the distance from the left edge of the frame in pixels
 * @param y the distance from the top edge of the frame in pixels
 * @param visible whether the point is in sight; where it is not, its place is a guess
 */
public record GGenTrackedPoint(double x, double y, boolean visible) {}
