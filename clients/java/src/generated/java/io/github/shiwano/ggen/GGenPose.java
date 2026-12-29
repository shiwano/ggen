// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * A person in an image.
 *
 * @param keypoints the 133 keypoints of COCO-WholeBody in its order
 */
public record GGenPose(List<GGenKeypoint> keypoints) {}
