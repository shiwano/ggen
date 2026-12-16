// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

/**
 * An input file: a path in a request. The request of a result has the upload the session ran with
 * in its place. {@link GGenInputs#media} makes one.
 *
 * @param path the path of the file, relative to the current directory
 * @param upload the uploaded content, {@code sha256:<hex>}
 */
public record GGenMedia(String path, String upload) {}
