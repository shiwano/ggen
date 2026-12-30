// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * The contents of a {@link GGenDetections}.
 *
 * @param detections The objects found, by descending score.
 */
public record GGenDetectionsContent(List<GGenDetection> detections) {}
