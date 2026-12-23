<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Illuminate\Http\Request;

/**
 * Where the application says that it is, `app.url`. A client trusts the servers of a panel by their URLs, and a request may
 * name any host.
 *
 * @internal
 */
final class ServerAddress
{
    public static function url(string $path): string
    {
        return rtrim(rtrim(config()->string('app.url'), '/').'/'.trim($path, '/'), '/');
    }

    public static function isCalled(Request $request): bool
    {
        return $request->getHost() === strtolower(parse_url(self::url(''), PHP_URL_HOST) ?: '');
    }
}
