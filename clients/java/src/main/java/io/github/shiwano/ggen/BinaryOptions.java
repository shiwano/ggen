package io.github.shiwano.ggen;

import java.nio.file.Path;
import java.util.function.Consumer;

record BinaryOptions(
    Path binaryDir,
    boolean pruneBinaries,
    boolean download,
    Consumer<GGenDownloadProgress> onDownload,
    String releases) {}
