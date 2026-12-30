// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * An object followed through a video.
 *
 * @param id the {@code id}
 * @param label The name of the object's class, or the prompt that names it.
 * @param boxes Where the object is, by frame.
 */
public record GGenObjectTrack(int id, String label, List<GGenTrackedBox> boxes) {}
