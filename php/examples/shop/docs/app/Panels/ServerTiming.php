<?php

declare(strict_types=1);

namespace Docs\Panels;

// #region panels/index/middleware-1
use Closure;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

final class ServerTiming
{
    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $started = hrtime(true);
        $response = $next($request);
        $response->headers->set('Server-Timing', 'app;dur='.intdiv(hrtime(true) - $started, 1_000_000));

        return $response;
    }
}
// #endregion panels/index/middleware-1
