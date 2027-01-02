<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Security\Origin;
use RuntimeException;

/** @internal */
final class PublicFile
{
    /**
     * On the page's own origin without its name, since behind a proxy that the application doesn't trust, it names the
     * address that the proxy asked for. An asset URL of the application's own stays as it is.
     */
    public static function url(string $path): string
    {
        $url = asset($path);
        $origin = Origin::of(url('/'));

        return $origin !== null && str_starts_with($url, "{$origin}/") ? substr($url, strlen($origin)) : $url;
    }

    /** The file's URL at its content's hash, which a browser may keep for good. */
    public static function versionedUrl(string $url, string $path): string
    {
        return self::url($url).'?id='.self::hash($path);
    }

    public static function hash(string $path): string
    {
        return is_file($path) ? (string) hash_file('xxh64', $path) : throw new RuntimeException("The panel's file [{$path}] isn't there. Build it first.");
    }
}
