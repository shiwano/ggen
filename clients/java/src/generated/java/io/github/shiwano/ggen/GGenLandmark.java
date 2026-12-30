// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * A point of a face.
 *
 * @param x In pixels from the left edge of the image, which it can lie outside of.
 * @param y In pixels from the top edge of the image, which it can lie outside of.
 */
public record GGenLandmark(double x, double y) {}
