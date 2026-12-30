// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * A {@code TranscriptSpan}.
 *
 * @param text the {@code text}
 * @param start Seconds from the start of the audio.
 * @param end Seconds from the start of the audio.
 * @param speaker The speaker's label, null when the family does not tell speakers apart.
 */
public record GGenTranscriptSpan(String text, double start, double end, String speaker) {}
