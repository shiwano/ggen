// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * A part of a {@link GGenTranscriptContent}.
 *
 * @param text the text
 * @param start the start in seconds from the start of the audio
 * @param end the end in seconds from the start of the audio
 * @param speaker the speaker's label, or null when the family does not tell speakers apart
 */
public record GGenTranscriptSpan(String text, double start, double end, String speaker) {}
