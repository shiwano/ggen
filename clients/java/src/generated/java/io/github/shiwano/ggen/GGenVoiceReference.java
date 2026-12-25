// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * A voice sample. {@link GGenInputs#voiceReference} makes one.
 *
 * @param audio the voice
 * @param text what the voice says, or null
 */
public record GGenVoiceReference(GGenMedia audio, String text) {}
