// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * How likely a class is.
 *
 * @param label The name of the class.
 * @param score From 0 to 1. Those of all classes add up to 1.
 */
public record GGenClassScore(String label, double score) {}
