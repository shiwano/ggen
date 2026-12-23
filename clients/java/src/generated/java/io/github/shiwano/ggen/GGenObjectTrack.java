// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * An object followed through a video.
 *
 * @param id the number of the object, from 1
 * @param label the name of the object's class
 * @param boxes where the object is, by frame
 */
public record GGenObjectTrack(int id, String label, List<GGenTrackedBox> boxes) {}
