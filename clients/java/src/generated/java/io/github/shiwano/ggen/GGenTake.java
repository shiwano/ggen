// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * An earlier take. {@link GGenInputs#take} makes one.
 *
 * @param text the take's prompt
 * @param audio the take's audio
 */
public record GGenTake(String text, GGenMedia audio) {}
