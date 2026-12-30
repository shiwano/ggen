package io.github.shiwano.ggen;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import java.util.ArrayList;
import java.util.List;

/** A sequence of images, such as the frames of a video. */
public final class GGenImages extends GGenOutput {
  private final int count;
  private final int width;
  private final int height;
  private final double fps;
  private final List<GGenImage> items;

  GGenImages(JsonNode o, Moves moves) {
    super(Json.text(o, "name"), Json.text(o, "mediaType"));
    this.count = o.path("count").asInt();
    this.width = o.path("width").asInt();
    this.height = o.path("height").asInt();
    this.fps = o.path("fps").asDouble();
    List<GGenImage> images = new ArrayList<>();
    for (JsonNode item : o.path("items")) {
      if (Json.text(item, "file") == null) {
        throw new GGenException(
            GGenErrorCode.INTERNAL, "output " + name() + " has an item without a file");
      }
      ObjectNode image =
          Json.MAPPER
              .createObjectNode()
              .put("name", name() + "/" + images.size())
              .put("mediaType", mediaType())
              .put("width", width)
              .put("height", height);
      images.add(new GGenImage(image.setAll((ObjectNode) item), moves));
    }
    this.items = List.copyOf(images);
  }

  /** The number of images. */
  public int count() {
    return count;
  }

  /** The width of each image in pixels. */
  public int width() {
    return width;
  }

  /** The height of each image in pixels. */
  public int height() {
    return height;
  }

  /** The frame rate of the frames of a video, else 0. */
  public double fps() {
    return fps;
  }

  /** The images. */
  public List<GGenImage> items() {
    return items;
  }
}
