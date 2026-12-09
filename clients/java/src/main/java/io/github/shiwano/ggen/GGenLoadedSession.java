package io.github.shiwano.ggen;

/**
 * The model configuration a session holds.
 *
 * @param family the family, such as {@code krea2}
 * @param variant the variant, or null for the family's default
 * @param configId the ID of the configuration
 */
public record GGenLoadedSession(String family, String variant, String configId) {}
