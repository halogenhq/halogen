<?php

declare(strict_types=1);

namespace Docs\Security;

// #region production/security/network-middleware
use Closure;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

final class OnlyFromTheShop
{
    // The addresses of the office and the warehouse.
    private const array SHOP_NETWORK = ['203.0.113.10', '203.0.113.20'];

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        abort_unless(in_array($request->ip(), self::SHOP_NETWORK, true), 403);

        return $next($request);
    }
}
// #endregion production/security/network-middleware
