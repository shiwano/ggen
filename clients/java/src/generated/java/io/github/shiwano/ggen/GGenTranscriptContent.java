// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * The contents of a {@link GGenTranscript}.
 *
 * @param text the text
 * @param language the language's code, or null when no speech was heard
 * @param spans the parts in order, each a word, a character, a tokenizer piece or a speaker's turn
 *     by the family and the language
 */
public record GGenTranscriptContent(String text, String language, List<GGenTranscriptSpan> spans) {}
