<?php

declare(strict_types=1);

namespace Halogen\Mcp\Middleware;

use Closure;
use Halogen\Mcp\Mcp;
use Halogen\PanelDefinition;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\AccessDeniedHttpException;

/**
 * Refuses a page of another origin before anyone reads its credential, which stops DNS rebinding.
 *
 * @internal
 */
final readonly class RefuseForeignOrigins
{
    public function __construct(private PanelDefinition $panel) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $origin = $request->headers->get('Origin');
        if ($origin === null || in_array(Mcp::originOf($origin), [$request->getSchemeAndHttpHost(), ...$this->panel->programs->mcp->allowedOrigins ?? []], true)) {
            return $next($request);
        }

        throw new AccessDeniedHttpException('The request\'s origin may not reach this server.');
    }
}
