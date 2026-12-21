// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * A pixel in an image.
 *
 * @param x the column from the left
 * @param y the row from the top
 * @param foreground whether the pixel belongs to the subject, or null for true
 */
public record GGenPoint(int x, int y, Boolean foreground) {}
