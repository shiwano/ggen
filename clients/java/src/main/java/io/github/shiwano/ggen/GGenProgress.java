package io.github.shiwano.ggen;

/**
 * A job's status and how far it has progressed.
 *
 * @param status {@code queued}, {@code running}, or another status of the job
 * @param queuePosition the position in the queue while queued, else null
 * @param fraction the progress of {@code status} from 0 to 1, or null while unknown
 */
public record GGenProgress(String status, Integer queuePosition, Double fraction) {}
