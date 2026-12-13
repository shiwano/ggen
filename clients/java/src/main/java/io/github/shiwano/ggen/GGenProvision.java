package io.github.shiwano.ggen;

/**
 * How far the instance of a session on a GPU cloud has started.
 *
 * @param name the session's name, such as the Runpod name
 * @param status {@code creating} the instance, {@code starting} its container, or {@code waiting}
 *     for its server
 * @param elapsedMs the milliseconds since the session started
 */
public record GGenProvision(String name, String status, long elapsedMs) {}
