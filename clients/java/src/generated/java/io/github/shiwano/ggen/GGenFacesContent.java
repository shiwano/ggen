// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * The contents of a {@link GGenFaces}.
 *
 * @param faces The faces found, by descending score.
 */
public record GGenFacesContent(List<GGenFace> faces) {}
