// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * Where an object is in a frame of a video.
 *
 * @param frame 0-based.
 * @param score From 0 to 1.
 * @param box the {@code box}
 */
public record GGenTrackedBox(int frame, double score, GGenBox box) {}
