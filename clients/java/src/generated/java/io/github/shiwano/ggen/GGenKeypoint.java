// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * A point of a body.
 *
 * @param x the distance from the left edge of the image in pixels
 * @param y the distance from the top edge of the image in pixels
 * @param score the score; at 0 or below, the point has no meaning
 */
public record GGenKeypoint(double x, double y, double score) {}
