<?php

declare(strict_types=1);

namespace Halogen\Http;

/**
 * A directory of a package, whose files the panel serves under `/vendor/{namespace}/`.
 *
 * @internal
 */
final readonly class PackageFiles
{
    // A file of another type, such as a compressed copy or a source, isn't served.
    private const array TYPES = [
        'css' => 'text/css; charset=utf-8',
        'js' => 'text/javascript; charset=utf-8',
        'json' => 'application/json',
        'wasm' => 'application/wasm',
        'md' => 'text/markdown; charset=utf-8',
        'woff2' => 'font/woff2',
        'woff' => 'font/woff',
        'avif' => 'image/avif',
        'webp' => 'image/webp',
        'png' => 'image/png',
        'jpg' => 'image/jpeg',
        'svg' => 'image/svg+xml',
    ];

    private const array COMPRESSIBLE = ['css', 'js', 'json', 'md', 'svg', 'wasm'];

    public function __construct(private string $directory) {}

    /** Whether the name is free for a plugin or a theme to serve its files under. */
    public static function isNamespace(string $name): bool
    {
        return preg_match('/^[a-z0-9]+(-[a-z0-9]+)*$/D', $name) === 1 && $name !== 'halogen' && ! str_starts_with($name, 'halogen-');
    }

    /** The file as the browser gets it, or null where the directory serves none of the name. */
    public function serve(string $file, bool $isNamedByContent = false): ?StaticFile
    {
        $directory = realpath($this->directory);
        // PHP throws on a path with a null byte, which a URL may hold.
        $path = str_contains($file, "\0") ? false : realpath("{$this->directory}/{$file}");
        $extension = pathinfo($file, PATHINFO_EXTENSION);
        $type = self::TYPES[$extension] ?? null;
        // A link in the directory leads to what it serves alone, too.
        if ($directory === false || $path === false || $type === null || ! str_starts_with($path, $directory.DIRECTORY_SEPARATOR) || ! is_file($path)) {
            return null;
        }

        return new StaticFile(
            type: $type,
            contents: (string) file_get_contents($path),
            brotli: is_file("{$path}.br") ? (string) file_get_contents("{$path}.br") : null,
            isNamedByContent: $isNamedByContent,
            isCompressible: in_array($extension, self::COMPRESSIBLE, true),
        );
    }
}
