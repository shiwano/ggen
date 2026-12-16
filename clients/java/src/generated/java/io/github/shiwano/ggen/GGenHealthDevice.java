// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * A device of the session's backend. Memory is in bytes.
 *
 * @param index the index of the device
 * @param name the name of the device
 * @param memoryFree the free memory
 * @param memoryTotal the memory
 */
public record GGenHealthDevice(int index, String name, long memoryFree, long memoryTotal) {}
