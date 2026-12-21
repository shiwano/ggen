// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * The contents of a {@link GGenEmbedding}.
 *
 * @param vector the vector of unit length: the dot product of two vectors is their cosine
 *     similarity
 */
public record GGenEmbeddingContent(List<Double> vector) {}
