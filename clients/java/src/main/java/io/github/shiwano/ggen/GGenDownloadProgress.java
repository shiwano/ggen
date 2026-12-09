package io.github.shiwano.ggen;

/**
 * The progress of downloading the binary of a backend, in bytes.
 *
 * @param backend the backend whose binary downloads
 * @param completed the bytes downloaded
 * @param total the size of the archive
 */
public record GGenDownloadProgress(GGenBackend backend, long completed, long total) {}
