// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * Where an object is in a frame of a video.
 *
 * @param frame the 0-based frame
 * @param score the score, from 0 to 1
 * @param box the region of the object
 */
public record GGenTrackedBox(int frame, double score, GGenBox box) {}
