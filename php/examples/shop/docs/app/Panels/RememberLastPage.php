<?php

declare(strict_types=1);

namespace Docs\Panels;

// #region panels/index/session-read-only
use Closure;
use Halogen\Http\SessionUse;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

final class RememberLastPage
{
    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        if (! SessionUse::isReadOnly($request)) {
            $request->session()->put('last_page', $request->fullUrl());
        }

        return $next($request);
    }
}
// #endregion panels/index/session-read-only
