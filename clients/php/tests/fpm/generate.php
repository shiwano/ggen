<?php

declare(strict_types=1);

// Run by php-fpm in FpmTest: opens a session with the options of the request and generates an image.

require \dirname(__DIR__, 2) . '/vendor/autoload.php';

use GGen\GGen;

$options = json_decode((string) $_SERVER['GGEN_OPTIONS'], true, 512, JSON_THROW_ON_ERROR);
$ggen = GGen::open(...$options);
$loaded = $ggen->health()['loaded']['family'] ?? null;
$image = $ggen->generate('krea2/image.generate', ['prompt' => 'A white ceramic teapot.', 'width' => 256, 'height' => 256])['image'];

header('Content-Type: application/json');
echo json_encode([
    'pid' => $ggen->pid(),
    'loaded' => $loaded,
    'width' => $image->width ?? null,
    'path' => $image->save((string) $_SERVER['GGEN_OUT']),
]);
