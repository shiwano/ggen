// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * The contents of a {@link GGenTranscript}.
 *
 * @param text the {@code text}
 * @param language The language's code, null when no speech was heard or the family did not identify
 *     it.
 * @param spans The transcript's parts in order, each a word, a character, a tokenizer piece or a
 *     speaker's turn by the family and the language.
 */
public record GGenTranscriptContent(String text, String language, List<GGenTranscriptSpan> spans) {}
