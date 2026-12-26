<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Illuminate\Http\Request;
use Illuminate\Routing\Route;
use Illuminate\Support\Str;
use Illuminate\Support\Uri;

/**
 * Where the application says that it is, `app.url`, or the host that a panel or a tenant has of its own. A client trusts the
 * servers of a panel by their URLs, and a request may name any host.
 *
 * @internal
 */
final class ServerAddress
{
    /** As a client's URL parser writes it, since clients and tokens repeat the address and each comparison is exact. */
    public static function url(string $path, ?string $host = null): string
    {
        $root = Uri::of(config()->string('app.url'));
        $address = $host === null ? $root->value() : Str::replaceFirst("://{$root->host()}", "://{$host}", $root->value());

        return rtrim(rtrim($address, '/').'/'.trim($path, '/'), '/');
    }

    /** Where a person opens the path: at the application's own, and without what `app.url` may hold beside its address. */
    public static function opened(string $path, ?string $host = null): string
    {
        $url = parse_url(config()->string('app.url'));
        $below = rtrim(rtrim($url['path'] ?? '', '/').'/'.trim($path, '/'), '/');

        return isset($url['scheme'], $url['host']) ? "{$url['scheme']}://".($host ?? $url['host']).(isset($url['port']) ? ":{$url['port']}" : '').$below : '/'.trim($path, '/');
    }

    /** At the host that the request called. */
    public static function called(Request $request, string $path): string
    {
        return self::url($path, self::isOfRoute($request) ? $request->getHost() : null);
    }

    public static function isCalled(Request $request): bool
    {
        return self::isOfRoute($request) || $request->getHost() === parse_url(self::url(''), PHP_URL_HOST);
    }

    // The router compared the host already.
    private static function isOfRoute(Request $request): bool
    {
        $route = $request->route();

        return $route instanceof Route && $route->getDomain() !== null;
    }
}
