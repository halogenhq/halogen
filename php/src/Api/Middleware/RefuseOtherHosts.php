<?php

declare(strict_types=1);

namespace Halogen\Api\Middleware;

use Closure;
use Halogen\Ai\ServerAddress;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * Serves a client at the application's own host alone, which a page of another site can't stand in for.
 *
 * @internal
 */
final class RefuseOtherHosts
{
    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        abort_unless(ServerAddress::isCalled($request), Response::HTTP_MISDIRECTED_REQUEST, 'The server answers at '.ServerAddress::url('').', which the application sets as its APP_URL.');

        return $next($request);
    }
}
