package io.github.shiwano.ggen;

import java.io.IOException;
import java.io.InputStream;
import java.nio.file.AtomicMoveNotSupportedException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.nio.file.attribute.BasicFileAttributes;
import java.util.List;

/**
 * An output file. It is removed after {@link GGenOptions#outputTtl} or at {@link GGen#close} unless
 * saved.
 */
public abstract sealed class GGenFile extends GGenOutput
    permits GGenImage,
        GGenAudio,
        GGenVideo,
        GGenTranscript,
        GGenBeats,
        GGenRaster,
        GGenIntrinsics,
        GGenEmbedding,
        GGenDetections,
        GGenShots,
        GGenTracks,
        GGenPoses,
        GGenFaces,
        GGenCaption,
        GGenClasses,
        GGenTrajectories,
        GGenCameras {
  private final long size;
  private final String sha256;
  private final Path origin;
  private final Moves moves;

  GGenFile(String name, String mediaType, long size, String sha256, Path origin, Moves moves) {
    super(name, mediaType);
    this.size = size;
    this.sha256 = sha256;
    this.origin = origin;
    this.moves = moves;
  }

  /** The size in bytes. */
  public long size() {
    return size;
  }

  /** The SHA-256 of the file, in lowercase hex. */
  public String sha256() {
    return sha256;
  }

  /**
   * The absolute path of the file.
   *
   * @throws IllegalStateException if another file was saved over it
   */
  public Path path() {
    Moves.Moved moved = moves.get(origin);
    if (moved == null) {
      return origin;
    }
    if (Files.exists(moved.path())) {
      Object now;
      try {
        now = identity(moved.path());
      } catch (IOException e) {
        return moved.path();
      }
      if (!now.equals(moved.identity())) {
        throw new IllegalStateException(
            moved.path() + " no longer holds " + name() + "; it was overwritten");
      }
    }
    return moved.path();
  }

  /** Reads the file. */
  public byte[] bytes() throws IOException {
    return Files.readAllBytes(path());
  }

  /** Opens the file for reading. */
  public InputStream open() throws IOException {
    return Files.newInputStream(path());
  }

  /**
   * Moves the file to {@code path}, copying it across file systems. {@link #path} returns {@code
   * path} afterwards, also in the result of a resubmitted job.
   */
  public void save(Path path) throws IOException {
    Path target = path.toAbsolutePath().normalize();
    if (target.getParent() != null) {
      Files.createDirectories(target.getParent());
    }
    Path source = path();
    try {
      Files.move(source, target, StandardCopyOption.ATOMIC_MOVE);
    } catch (AtomicMoveNotSupportedException e) {
      Path temp = Files.createTempFile(target.getParent(), target.getFileName() + ".", ".tmp");
      try {
        Files.copy(source, temp, StandardCopyOption.REPLACE_EXISTING);
        Files.move(temp, target, StandardCopyOption.ATOMIC_MOVE);
      } catch (IOException | RuntimeException failure) {
        Files.deleteIfExists(temp);
        throw failure;
      }
      Files.deleteIfExists(source);
    }
    moves.set(origin, new Moves.Moved(target, identity(target)));
  }

  /** Moves the file to {@code path}, as {@link #save(Path)}. */
  public void save(String path) throws IOException {
    save(Path.of(path));
  }

  private static Object identity(Path path) throws IOException {
    BasicFileAttributes attributes = Files.readAttributes(path, BasicFileAttributes.class);
    Object key = attributes.fileKey();
    return key != null
        ? key
        : List.of(attributes.size(), attributes.lastModifiedTime(), attributes.creationTime());
  }
}
