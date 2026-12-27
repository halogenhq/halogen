<?php

declare(strict_types=1);

namespace Halogen\Mcp\Middleware;

use Closure;
use Illuminate\Http\Request;
use Illuminate\Support\Str;
use Symfony\Component\HttpFoundation\Response;

/**
 * Remembers for a client older than MCP 2026-07-28, which says what it can do once, at `initialize`, that it draws screens:
 * in the session's ID, which it sends back with each request. The ID opens nothing that a client couldn't declare itself,
 * so it is neither signed nor stored.
 *
 * @internal
 */
final class KeepScreens
{
    private const string HEADER = 'Mcp-Session-Id';

    private const string DRAWS = 'screens.';

    private const string ATTRIBUTE = 'halogen.mcp.draws_screens';

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $response = $next($request);
        if ($request->attributes->has(self::ATTRIBUTE)) {
            $response->headers->set(self::HEADER, self::DRAWS.Str::uuid()->toString());
        }

        return $response;
    }

    public static function keep(Request $request): void
    {
        $request->attributes->set(self::ATTRIBUTE, true);
    }

    public static function kept(Request $request): bool
    {
        return str_starts_with((string) $request->header(self::HEADER), self::DRAWS);
    }
}
