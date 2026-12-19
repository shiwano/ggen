// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * A voice sample. {@link GGenInputs#reference} makes one.
 *
 * @param audio the voice
 * @param text what the voice says, or null to transcribe it
 */
public record GGenReference(GGenMedia audio, String text) {}
