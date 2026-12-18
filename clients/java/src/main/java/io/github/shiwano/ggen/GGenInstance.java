package io.github.shiwano.ggen;

/**
 * An instance a session started on a GPU cloud, as {@code ggen instances list} gives it.
 *
 * @param provider {@code runpod}
 * @param id the provider's ID of the instance
 * @param name the session's name, such as the Runpod name
 * @param gpu the GPU ID
 * @param status the provider's status of the instance
 * @param createdAt when it was created
 * @param url the URL of its server, for opening a session with {@link GGenOptions#url}
 * @param jobs the queued and running jobs, or null when its server does not answer
 */
public record GGenInstance(
    String provider,
    String id,
    String name,
    String gpu,
    String status,
    String createdAt,
    String url,
    Integer jobs) {}
