// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * An input file placed at a frame. {@link GGenInputs#guide} makes one.
 *
 * @param path the path of the file, relative to the current directory
 * @param upload the uploaded content, {@code sha256:<hex>}
 * @param frame the 0-based frame
 */
public record GGenGuideMedia(String path, String upload, int frame) {}
