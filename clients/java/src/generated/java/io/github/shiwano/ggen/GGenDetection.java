// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * An object found in an image.
 *
 * @param box the region of the object
 * @param label the name of the object's class
 * @param score the score, from 0 to 1
 */
public record GGenDetection(GGenBox box, String label, double score) {}
