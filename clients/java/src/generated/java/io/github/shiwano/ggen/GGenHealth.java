// Generated from openapi.json by `./gradlew generate`. Do not edit.

package io.github.shiwano.ggen;

import java.util.List;

/**
 * The state of the server.
 *
 * @param status {@code ready} while the server runs
 * @param version the version of the server
 * @param backend the backend the server runs
 * @param device the index of the device in {@code devices} that runs jobs
 * @param devices the devices of the backend with their free memory
 * @param loaded the loaded model, or null
 */
public record GGenHealth(
    String status,
    String version,
    GGenBackend backend,
    int device,
    List<GGenHealthDevice> devices,
    GGenLoadedSession loaded) {}
