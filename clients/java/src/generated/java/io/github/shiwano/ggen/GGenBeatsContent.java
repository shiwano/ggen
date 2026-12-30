// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * The contents of a {@link GGenBeats}.
 *
 * @param beats Each beat's time in seconds from the start of the audio, in order.
 * @param downbeats The beats that start a bar, in order.
 */
public record GGenBeatsContent(List<Double> beats, List<Double> downbeats) {}
