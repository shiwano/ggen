package io.github.shiwano.ggen;

/**
 * The audio track of a {@link GGenVideo}.
 *
 * @param sampleRate the sample rate in Hz
 * @param channels the number of channels
 */
public record GGenAudioTrack(int sampleRate, int channels) {}
