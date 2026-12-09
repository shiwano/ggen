package io.github.shiwano.ggen;

/**
 * A line of a job log.
 *
 * @param level the level, such as {@code info}
 * @param message the line
 */
public record GGenLogRecord(String level, String message) {}
