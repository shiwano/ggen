package io.github.shiwano.ggen;

/**
 * A device of a backend, as {@code ggen devices} lists it.
 *
 * @param backend the backend
 * @param index the index of the device among those of its backend
 * @param name the name of the device
 * @param memoryTotal the memory of the device in bytes, 0 for the CPU
 */
public record GGenDevice(GGenBackend backend, int index, String name, long memoryTotal) {}
