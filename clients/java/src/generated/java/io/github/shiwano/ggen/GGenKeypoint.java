// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * A point of a body.
 *
 * @param x In pixels from the left edge of the image, which it can lie outside of.
 * @param y In pixels from the top edge of the image, which it can lie outside of.
 * @param score How sure the model is of the point. At 0 or below, {@code x} and {@code y} have no
 *     meaning.
 */
public record GGenKeypoint(double x, double y, double score) {}
