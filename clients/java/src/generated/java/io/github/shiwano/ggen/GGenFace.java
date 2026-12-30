// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * A face found in an image.
 *
 * @param box the {@code box}
 * @param landmarks The five of the face, in order: the subject's right eye, left eye, nose tip,
 *     right mouth corner and left mouth corner.
 * @param score From 0 to 1.
 */
public record GGenFace(GGenBox box, List<GGenLandmark> landmarks, double score) {}
