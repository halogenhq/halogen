<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Closure;
use Halogen\Accounts\Impersonation;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * A client would keep acting as the user after the impersonation.
 *
 * @internal
 */
final readonly class RefuseImpersonator
{
    public function __construct(private Impersonation $impersonation) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        abort_if($this->impersonation->isActive($request), Response::HTTP_FORBIDDEN);

        return $next($request);
    }
}
