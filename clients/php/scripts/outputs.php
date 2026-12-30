<?php

declare(strict_types=1);

const GENERATED = '// Generated from openapi.json by scripts/generate.php.';
/** The class of a nested object, by `<Output>.<property>`. */
const NESTED_CLASSES = ['Video.audio' => 'AudioTrack'];
/** The keys the base class `Output` reads. */
const FILE_KEYS = ['name', 'type', 'mediaType', 'size', 'sha256', 'file'];

/**
 * Writes the class of each output type and of its contents to `dir`, and returns the class of each type.
 * `Images` is written by hand.
 *
 * @param array<string, array<string, mixed>> $schemas
 *
 * @return array<string, string>
 */
function generateOutputs(array $schemas, string $dir): array
{
    $classes = [];
    $files = [];
    foreach ($schemas['SessionOutput']['discriminator']['mapping'] as $type => $ref) {
        $event = $schemas[refName($ref)];
        $name = $classes[$type] = substr(refName($ref), strlen('Session'), -strlen('Output'));
        if (!isset($event['properties']['file'])) {
            continue;
        }
        if ($event['properties']['mediaType']['enum'] !== ['application/json']) {
            $files[$name] = metadataFile($name, $event, $files);
            continue;
        }
        $files[$name] = contentFile($name, $event);
        $files["{$name}Content"] = valueClass("{$name}Content", ['description' => "The contents of `{$name}`."] + $schemas[$name]);
        foreach (heldSchemas($schemas, $name) as $held) {
            $files[$held] = valueClass($held, $schemas[$held]);
        }
    }
    foreach (glob("{$dir}/*.php") ?: [] as $path) {
        if (str_contains((string) file_get_contents($path), GENERATED)) {
            unlink($path);
        }
    }
    foreach ($files as $name => $body) {
        $uses = '';
        foreach (['Json' => 'Json::', 'Moves' => 'Moves $'] as $internal => $use) {
            if (str_contains($body, $use)) {
                $uses .= "use GGen\\Internal\\{$internal};\n";
            }
        }
        $header = "<?php\n\ndeclare(strict_types=1);\n\n" . GENERATED . "\n\nnamespace GGen;\n\n";
        file_put_contents("{$dir}/{$name}.php", $header . ($uses === '' ? '' : "{$uses}\n") . $body);
    }

    return $classes;
}

/**
 * The schemas that `name` holds at any depth, but `Box`, which is an array shape.
 *
 * @param array<string, array<string, mixed>> $schemas
 *
 * @return list<string>
 */
function heldSchemas(array $schemas, string $name): array
{
    $held = [];
    array_walk_recursive($schemas[$name], static function (mixed $value, int|string $key) use ($schemas, &$held): void {
        if ($key === '$ref' && refName($value) !== 'Box') {
            array_push($held, refName($value), ...heldSchemas($schemas, refName($value)));
        }
    });

    return $held;
}

/**
 * The properties in the order of `required`, then the optional ones.
 *
 * @param array<string, mixed> $schema
 *
 * @return array<string, array<string, mixed>>
 */
function orderedProperties(array $schema): array
{
    return array_replace(array_intersect_key(array_flip($schema['required']), $schema['properties']), $schema['properties']);
}

/** @param list<string> $lines */
function docComment(array $lines, string $indent = ''): string
{
    if ($lines === []) {
        return '';
    }
    if (count($lines) === 1) {
        return "{$indent}/** {$lines[0]} */\n";
    }

    return "{$indent}/**\n" . implode('', array_map(static fn(string $line): string => rtrim("{$indent} * {$line}") . "\n", $lines)) . "{$indent} */\n";
}

/** @param array<string, mixed> $schema */
function contentFile(string $name, array $schema): string
{
    return docComment([$schema['description']]) . <<<PHP
        final class {$name} extends Output
        {
            /** The parsed contents of the file. */
            public function read(): {$name}Content
            {
                return {$name}Content::from(\$this->json());
            }
        }

        PHP;
}

/**
 * @param array<string, mixed>  $schema
 * @param array<string, string> $files  gets the class of each nested object
 */
function metadataFile(string $name, array $schema, array &$files): string
{
    $fields = '';
    $assignments = '';
    foreach (array_diff_key(orderedProperties($schema), array_flip(FILE_KEYS)) as $key => $property) {
        $optional = !in_array($key, $schema['required'], true);
        $doc = isset($property['description']) ? [$property['description']] : [];
        $literal = count($property['enum'] ?? []) === 1 ? literal($property['enum'][0]) : null;
        if ($literal !== null) {
            $doc[] = "@var {$literal}" . ($optional ? '|null' : '');
        }
        if ($property['type'] === 'object') {
            $class = NESTED_CLASSES["{$name}.{$key}"] ?? $name . ucfirst($key);
            $files[$class] = valueClass($class, ['description' => "The `{$key}` of `{$name}`."] + $property);
        }
        [$type, $value] = match ($property['type']) {
            'integer' => ['int', "Json::int(\$output, '{$key}') ?? 0"],
            'number' => ['int|float', "Json::number(\$output, '{$key}')"],
            'string' => ['string', $literal ?? "Json::string(\$output, '{$key}')"],
            'boolean' => ['bool', "\$output['{$key}'] === true"],
            'object' => [$class, "{$class}::from(Json::toArray(\$output['{$key}'] ?? null))"],
            default => throw new RuntimeException("{$name}.{$key}: unsupported schema " . json_encode($property)),
        };
        if ($optional) {
            $type = str_contains($type, '|') ? "{$type}|null" : "?{$type}";
            $value = match ($property['type']) {
                'integer' => "Json::int(\$output, '{$key}')",
                'object' => "\\is_array(\$output['{$key}'] ?? null) ? {$class}::from(\$output['{$key}']) : null",
                default => "isset(\$output['{$key}']) ? {$value} : null",
            };
        }
        $fields .= docComment($doc, '    ') . "    public readonly {$type} \${$key};\n";
        $assignments .= "        \$this->{$key} = {$value};\n";
    }

    return docComment(isset($schema['description']) ? [$schema['description']] : []) . <<<PHP
        final class {$name} extends Output
        {
        {$fields}
            /**
             * @internal
             *
             * @param array<mixed> \$output
             */
            public function __construct(array \$output, Moves \$moves)
            {
                parent::__construct(\$output, \$moves);
        {$assignments}    }
        }

        PHP;
}

/**
 * A readonly class of the properties, made by its `from`.
 *
 * @param array<string, mixed> $schema
 */
function valueClass(string $name, array $schema): string
{
    $doc = isset($schema['description']) ? [$schema['description']] : [];
    $params = [];
    $fields = '';
    $values = '';
    foreach (orderedProperties($schema) as $key => $property) {
        [$native, $type, $value] = contentType("{$name}.{$key}", $property, "\$value['{$key}'] ?? null");
        $description = $property['description'] ?? null;
        if ($native !== $type || $description !== null) {
            $params[] = "@param {$type} \${$key}" . ($description === null ? '' : " {$description}");
        }
        $fields .= "        public {$native} \${$key},\n";
        $values .= "            {$value},\n";
    }
    if (str_contains($values, 'Json::box(')) {
        array_push($doc, ...($doc === [] ? [] : ['']), ...['@phpstan-import-type Box from Kinds']);
    }

    return docComment($doc) . "final readonly class {$name}\n{\n" . docComment($params, '    ') . <<<PHP
            public function __construct(
        {$fields}    ) {}

            /**
             * @internal
             *
             * @param array<mixed> \$value
             */
            public static function from(array \$value): self
            {
                return new self(
        {$values}        );
            }
        }

        PHP;
}

/**
 * The native type, the PHPStan type and the decoding of `value`.
 *
 * @param array<string, mixed> $schema
 *
 * @return array{string, string, string}
 */
function contentType(string $path, array $schema, string $value): array
{
    if (isset($schema['$ref'])) {
        $class = refName($schema['$ref']);

        return $class === 'Box' ? ['array', 'Box', "Json::box({$value})"] : [$class, $class, "{$class}::from(Json::toArray({$value}))"];
    }
    if ($schema['type'] === 'array') {
        [$native, $type, $item] = contentType($path, $schema['items'], '$item');

        return ['array', "list<{$type}>", "Json::list({$value}, static fn(mixed \$item): {$native} => {$item})"];
    }

    return match ($schema['type']) {
        'number' => ['float', 'float', "Json::toFloat({$value})"],
        'integer' => ['int', 'int', "Json::toInt({$value})"],
        'string' => ['string', 'string', "Json::toString({$value}) ?? ''"],
        ['string', 'null'] => ['?string', '?string', "Json::toString({$value})"],
        'boolean' => ['bool', 'bool', "({$value}) === true"],
        default => throw new RuntimeException("{$path}: unsupported schema " . json_encode($schema)),
    };
}
