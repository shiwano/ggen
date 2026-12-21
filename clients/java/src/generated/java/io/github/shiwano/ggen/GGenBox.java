// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * The region [x0, x1) × [y0, y1) in an image.
 *
 * @param x0 the left edge
 * @param y0 the top edge
 * @param x1 the right edge, exclusive
 * @param y1 the bottom edge, exclusive
 */
public record GGenBox(int x0, int y0, int x1, int y1) {}
