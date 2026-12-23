<?php

declare(strict_types=1);

namespace Halogen\Http;

use RuntimeException;

/** @internal */
final class PublicFile
{
    /** The file's URL at its content's hash, which a browser may keep for good. */
    public static function versionedUrl(string $url, string $path): string
    {
        return asset($url).'?id='.self::hash($path);
    }

    public static function hash(string $path): string
    {
        return is_file($path) ? (string) hash_file('xxh64', $path) : throw new RuntimeException("The panel's file [{$path}] isn't there. Build it first.");
    }
}
