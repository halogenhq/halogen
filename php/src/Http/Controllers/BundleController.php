<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\StaticFile;
use Halogen\Panels;

/** @internal */
final class BundleController
{
    // A file of another type, such as a compressed copy, isn't served by its own name.
    private const array TYPES = [
        'css' => 'text/css; charset=utf-8',
        'js' => 'text/javascript; charset=utf-8',
        'json' => 'application/json',
        'md' => 'text/markdown; charset=utf-8',
        'woff2' => 'font/woff2',
    ];

    public function __invoke(Panels $panels, string $file, string $renderer): StaticFile
    {
        $directory = realpath((string) $panels->renderer($renderer)?->directory);
        $path = realpath("{$directory}/{$file}");
        $type = self::TYPES[pathinfo($file, PATHINFO_EXTENSION)] ?? null;
        abort_if($directory === false || $path === false || $type === null, 404);
        abort_unless(str_starts_with($path, $directory.DIRECTORY_SEPARATOR) && is_file($path), 404);

        return new StaticFile(
            type: $type,
            contents: (string) file_get_contents($path),
            brotli: is_file("{$path}.br") ? (string) file_get_contents("{$path}.br") : null,
            isNamedByContent: str_starts_with($file, 'assets/'),
            isCompressible: $type !== self::TYPES['woff2'],
        );
    }
}
