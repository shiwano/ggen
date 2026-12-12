<?php

declare(strict_types=1);

namespace GGen\Internal;

use GGen\Cancellation;
use GGen\GGen;
use GGen\GGenException;
use GGen\Progress;

/**
 * @internal
 *
 * @phpstan-import-type Model from \GGen\Kinds
 */
final class Bundle
{
    /**
     * `GGen::bundle` with the binary that runs it given by `runner`.
     *
     * @param list<Model>                                                                             $models
     * @param list<string>                                                                            $backends
     * @param string|list<string>|null                                                                $modelDir
     * @param (callable(string, Progress): void)|null                                                 $onProgress
     * @param array{binaryDir?: string|null, backend: string, releases?: string|null, engine?: string|null} $runner
     */
    public static function run(
        array $runner,
        array $models = [],
        ?string $platform = null,
        array $backends = [],
        ?string $binaryDir = null,
        string|array|null $modelDir = null,
        ?string $hfToken = null,
        ?callable $onProgress = null,
        ?Cancellation $cancellation = null,
        bool $verify = false,
        ?string $civitaiToken = null,
    ): void {
        if (($binaryDir === null) !== ($backends === [])) {
            throw new GGenException('INPUT_INVALID', 'binaryDir, backends: only together', $binaryDir === null ? 'binaryDir' : 'backends');
        }
        if ($cancellation?->isCancelled() ?? false) {
            throw new GGenException('CANCELLED', 'the bundle was cancelled');
        }
        if ($binaryDir !== null) {
            Binary::placeBinaries($runner, $platform ?? Binary::platform(), $backends, $binaryDir, $cancellation);
        }
        if ($models === []) {
            return;
        }
        $ggen = GGen::open(
            modelDir: $modelDir,
            binaryDir: $runner['binaryDir'] ?? null,
            backend: $runner['backend'],
            engine: $runner['engine'] ?? null,
            hfToken: $hfToken,
            civitaiToken: $civitaiToken,
        );
        try {
            foreach ($models as $model) {
                $kind = \is_string($model) ? $model : $model['kind'];
                $ggen->fetch(
                    $kind,
                    \is_string($model) ? null : $model['components'] ?? null,
                    verify: $verify,
                    onProgress: $onProgress === null ? null : static function (Progress $progress) use ($onProgress, $kind): void {
                        $onProgress($kind, $progress);
                    },
                    cancellation: $cancellation,
                );
            }
        } finally {
            $ggen->close();
        }
    }
}
