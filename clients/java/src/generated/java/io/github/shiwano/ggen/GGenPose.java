// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * A person in an image.
 *
 * @param keypoints The 133 keypoints of COCO-WholeBody in its order: 17 of the body from the nose
 *     down, 6 of the feet, 68 of the face, 21 of the left hand and 21 of the right.
 */
public record GGenPose(List<GGenKeypoint> keypoints) {}
