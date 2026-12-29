// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * How likely a class is.
 *
 * @param label the name of the class
 * @param score the score, from 0 to 1; those of all classes add up to 1
 */
public record GGenClassScore(String label, double score) {}
