package io.github.shiwano.ggen;

/**
 * The progress of fetching the weights of a kind for {@link GGen#bundle}.
 *
 * @param kind the kind whose weights download
 * @param progress the progress of the fetch job
 */
public record GGenBundleProgress(String kind, GGenProgress progress) {}
