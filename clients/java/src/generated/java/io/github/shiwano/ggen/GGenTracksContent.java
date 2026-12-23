// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * The contents of a {@link GGenTracks}.
 *
 * @param fps the frame rate of the video
 * @param tracks the objects, by ID
 */
public record GGenTracksContent(double fps, List<GGenObjectTrack> tracks) {}
