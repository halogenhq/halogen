<?php

declare(strict_types=1);

namespace Docs\Tenancy;

// #region users-and-access/tenancy/tenant-middleware
use Closure;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Log;
use Symfony\Component\HttpFoundation\Response;

final readonly class LogStore
{
    public function __construct(private CurrentTenant $current) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        Log::withContext(['store' => $this->current->get()?->getRouteKey()]);

        return $next($request);
    }
}
// #endregion users-and-access/tenancy/tenant-middleware
