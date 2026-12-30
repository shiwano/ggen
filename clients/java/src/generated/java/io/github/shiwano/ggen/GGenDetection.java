// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * A {@code Detection}.
 *
 * @param box the {@code box}
 * @param label The name of the object's class, or the prompt that names it.
 * @param score From 0 to 1.
 */
public record GGenDetection(GGenBox box, String label, double score) {}
