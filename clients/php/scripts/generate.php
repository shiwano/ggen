<?php

declare(strict_types=1);

$root = dirname(__DIR__, 3);
$openapi = json_decode((string) file_get_contents("{$root}/openapi.json"), true, 512, JSON_THROW_ON_ERROR);
$schemas = $openapi['components']['schemas'];

$lines = [];
foreach ($schemas['JobRequest']['discriminator']['mapping'] as $kind => $ref) {
    if ($kind === 'fetch') {
        continue;
    }
    $schema = $schemas[substr($ref, strrpos($ref, '/') + 1)];
    $keys = array_map(static fn(string $key): string => var_export($key, true), $schema['x-media-inputs']);
    $lines[] = '        ' . var_export($kind, true) . ' => [' . implode(', ', $keys) . '],';
}

$entries = implode("\n", $lines);
file_put_contents(dirname(__DIR__) . '/src/Kinds.php', <<<PHP
<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

final class Kinds
{
    /** The input keys of each kind that hold files. */
    public const MEDIA_INPUTS = [
{$entries}
    ];
}

PHP);
