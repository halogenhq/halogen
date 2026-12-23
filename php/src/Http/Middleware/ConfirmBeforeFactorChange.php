<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Accounts\PasswordConfirmation;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final readonly class ConfirmBeforeFactorChange
{
    public function __construct(private PasswordConfirmation $confirmation) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        // A live validation of a provider's action runs nothing.
        if (! $request->isPrecognitive() && ! $this->confirmation->isRecentForSetUp($request)) {
            throw $this->confirmation->required($request);
        }

        return $next($request);
    }
}
