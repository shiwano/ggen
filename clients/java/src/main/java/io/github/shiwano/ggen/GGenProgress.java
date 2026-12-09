package io.github.shiwano.ggen;

/**
 * A job's status joined with the progress of its stage.
 *
 * @param status {@code queued}, {@code running}, or another status of the job
 * @param queuePosition the position in the queue while queued, else null
 * @param stage the stage while running, such as {@code sample}, else null
 * @param completed the steps of the stage completed
 * @param total the steps of the stage
 */
public record GGenProgress(
    String status, Integer queuePosition, String stage, long completed, long total) {}
