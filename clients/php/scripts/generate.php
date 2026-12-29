<?php

declare(strict_types=1);

$root = dirname(__DIR__, 3);
$openapi = json_decode((string) file_get_contents("{$root}/openapi.json"), true, 512, JSON_THROW_ON_ERROR);
$schemas = $openapi['components']['schemas'];

const OUTPUT_CLASSES = ['image' => 'Image', 'images' => 'Images', 'audio' => 'Audio', 'video' => 'Video', 'transcript' => 'Transcript', 'beats' => 'Beats', 'raster' => 'Raster', 'intrinsics' => 'Intrinsics', 'embedding' => 'Embedding', 'detections' => 'Detections', 'shots' => 'Shots', 'tracks' => 'Tracks', 'poses' => 'Poses', 'faces' => 'Faces', 'caption' => 'Caption', 'classes' => 'Classes', 'trajectories' => 'Trajectories', 'cameras' => 'Cameras'];
const FORMAT_KEYS = ['frames', 'images', 'image', 'audio', 'raster'];

function refName(string $ref): string
{
    return substr($ref, strrpos($ref, '/') + 1);
}

function literal(mixed $value): string
{
    return is_string($value) ? var_export($value, true) : json_encode($value, JSON_THROW_ON_ERROR);
}

/** @param array<string, mixed> $schema */
function fieldType(string $path, array $schema): string
{
    if (isset($schema['enum'])) {
        return implode('|', array_map(literal(...), $schema['enum']));
    }
    if (isset($schema['$ref'])) {
        return match (refName($schema['$ref'])) {
            'MediaRef' => 'Media',
            'GuideMedia' => 'GuideMedia',
            'VideoInput' => 'VideoInput',
            'Take' => 'Take',
            'VoiceReference' => 'VoiceReference',
            'Component' => 'Component',
            'ComponentWithLoras' => 'ComponentWithLoras',
            'Point' => 'Point',
            'Box' => 'Box',
            default => throw new RuntimeException("{$path}: unsupported {$schema['$ref']}"),
        };
    }

    return match ($schema['type'] ?? null) {
        'integer' => 'int',
        'number' => 'float|int',
        'string' => 'string',
        'boolean' => 'bool',
        'array' => 'list<' . fieldType($path, $schema['items']) . '>',
        default => throw new RuntimeException("{$path}: unsupported schema " . json_encode($schema)),
    };
}

/**
 * @param array<string, mixed> $schema
 * @param bool                 $optional every key is optional
 * @param list<string>         $excluded keys the shape refuses
 */
function shape(string $path, array $schema, bool $optional = false, array $excluded = []): string
{
    $required = $schema['required'] ?? [];
    $properties = $schema['properties'] ?? [];
    foreach ($excluded as $key) {
        $properties[$key] ??= ['not' => true];
    }
    ksort($properties);
    $fields = [];
    foreach ($properties as $key => $property) {
        if (preg_match('/^[A-Za-z_][A-Za-z0-9_]*$/', $key) !== 1) {
            throw new RuntimeException("{$path}: {$key} cannot be a shape key");
        }
        $mark = !$optional && in_array($key, $required, true) ? '' : '?';
        $fields[] = "{$key}{$mark}: " . (($property['not'] ?? null) === true ? 'never' : fieldType("{$path}.{$key}", $property));
    }

    return 'array{' . implode(', ', $fields) . '}';
}

/** @param array<string, array{required: bool, type: string}> $outputs */
function resultType(array $outputs): string
{
    ksort($outputs);
    $fields = [];
    foreach ($outputs as $key => $output) {
        $fields[] = $key . ($output['required'] ? '' : '?') . ': ' . OUTPUT_CLASSES[$output['type']];
    }

    return 'Result<array{' . implode(', ', $fields) . '}>';
}

/** @param array<string, mixed> $schema */
function formatsType(string $kind, array $schema): string
{
    if (!isset($schema['oneOf'])) {
        return shape("{$kind}: formats", $schema, optional: true);
    }

    $keys = array_merge(...array_map(static fn(array $variant): array => array_keys($variant['properties']), $schema['oneOf']));

    return implode('|', array_map(
        static fn(array $variant): string => shape("{$kind}: formats", $variant, excluded: array_values(array_unique($keys))),
        $schema['oneOf'],
    ));
}

$mapping = $schemas['JobRequest']['discriminator']['mapping'];
$kinds = array_values(array_filter(array_keys($mapping), static fn(string $kind): bool => $kind !== 'fetch'));
sort($kinds);

$media = [];
$aliases = [];
$entries = [];
$models = [];
foreach ($kinds as $kind) {
    $schemaName = refName($mapping[$kind]);
    $schema = $schemas[$schemaName];
    $props = $schema['properties'];
    $name = substr($schemaName, 0, -strlen('Request'));
    $keys = array_map(static fn(string $key): string => var_export($key, true), $schema['x-media-inputs']);
    $media[] = '        ' . var_export($kind, true) . ' => [' . implode(', ', $keys) . '],';

    $aliases[] = " * @phpstan-type {$name}Inputs " . shape("{$kind}: inputs", $props['inputs']);
    $aliases[] = " * @phpstan-type {$name}Params " . shape("{$kind}: params", $props['params'], optional: true);
    $aliases[] = " * @phpstan-type {$name}Formats " . formatsType($kind, $props['formats']);
    $aliases[] = " * @phpstan-type {$name}Components " . shape("{$kind}: components", $props['components'], optional: true);
    $aliases[] = " * @phpstan-type {$name}Result " . resultType($schema['x-outputs']);
    $results = array_fill_keys(FORMAT_KEYS, "{$name}Result");
    foreach ($schema['x-format-outputs'] ?? [] as $variant) {
        $aliases[] = " * @phpstan-type {$name}{$variant['name']}Result " . resultType($variant['outputs']);
        $results[$variant['key']] = "{$name}{$variant['name']}Result";
    }
    $byFormat = implode('', array_map(static fn(string $key, string $type): string => ", {$key}Result: {$type}", array_keys($results), $results));
    $entries[] = ' *     ' . var_export($kind, true)
        . ": array{inputs: {$name}Inputs, params: {$name}Params, formats: {$name}Formats, components: {$name}Components, result: {$name}Result{$byFormat}},";
    $models[] = 'array{kind: ' . var_export($kind, true) . ", components?: {$name}Components|null}";
}

$mediaEntries = implode("\n", $media);
$aliasLines = implode("\n", $aliases);
$entryLines = implode("\n", $entries);
$modelType = implode('|', $models);
file_put_contents(dirname(__DIR__) . '/src/Kinds.php', <<<PHP
<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

/**
 * The PHPStan types of each kind's request and result, by the kind's request schema name:
 * `<Name>Inputs`, `<Name>Params`, `<Name>Formats`, `<Name>Components`, `<Name>Result` under the
 * default `formats`, and for a `video.*` operation `<Name>VideoFramesResult`, `<Name>FramesResult`,
 * `<Name>FrameResult` and `<Name>AudioResult` under `formats` with `frames`, `images`, `image` and
 * `audio`. `KindMap` maps each kind to them, with the result under `formats` with each of those keys as `<key>Result`.
 *
 * @phpstan-type Media string|\SplFileInfo|array{path: string}|array{upload: string}
 * @phpstan-type GuideMedia array{frame: int, path: string}|array{frame: int, upload: string}
 * @phpstan-type VideoInput Media|array{frames: list<Media>, fps: float|int, audio?: Media}
 * @phpstan-type Take array{text: string, audio: Media}
 * @phpstan-type VoiceReference array{audio: Media, text?: string}
 * @phpstan-type Lora array{file: string, sha256?: string, strength?: float|int, url?: string}
 * @phpstan-type Component array{sha256?: never, url?: never}|array{file: string, sha256?: string, url?: string}
 * @phpstan-type ComponentWithLoras array{loras?: list<Lora>, sha256?: never, url?: never}|array{file: string, loras?: list<Lora>, sha256?: string, url?: string}
 * @phpstan-type Point array{x: int, y: int, foreground?: bool}
 * @phpstan-type Box array{x0: int, y0: int, x1: int, y1: int}
{$aliasLines}
 * @phpstan-type KindMap array{
{$entryLines}
 * }
 * @phpstan-type Kind key-of<KindMap>
 * @phpstan-type Model Kind|{$modelType}
 */
final class Kinds
{
    /** The input keys of each kind that hold files. */
    public const MEDIA_INPUTS = [
{$mediaEntries}
    ];
}

PHP);
