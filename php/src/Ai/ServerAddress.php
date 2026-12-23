<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Illuminate\Http\Request;
use Illuminate\Support\Uri;

/**
 * Where the application says that it is, `app.url`. A client trusts the servers of a panel by their URLs, and a request may
 * name any host.
 *
 * @internal
 */
final class ServerAddress
{
    /** As a client's URL parser writes it, since clients and tokens repeat the address and each comparison is exact. */
    public static function url(string $path): string
    {
        return rtrim(rtrim(Uri::of(config()->string('app.url'))->value(), '/').'/'.trim($path, '/'), '/');
    }

    public static function isCalled(Request $request): bool
    {
        return $request->getHost() === parse_url(self::url(''), PHP_URL_HOST);
    }
}
