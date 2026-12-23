<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Accounts\LoginFlow;
use Halogen\Accounts\MultiFactor\SecondFactors;
use Halogen\Http\Catalog;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Symfony\Component\HttpFoundation\Response;

/**
 * Keeps a logged-in user out until this browser passed their second factor.
 *
 * @internal
 */
final readonly class RequireSecondFactor
{
    public function __construct(private SecondFactors $factors, private LoginFlow $flow) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $user = Auth::user();
        if ($user === null || ! $this->factors->awaitsChallenge($request, $user)) {
            return $next($request);
        }
        abort_if($request->expectsJson(), Response::HTTP_FORBIDDEN, Catalog::current()->message('auth.multi_factor.challenge.required'));

        return redirect()->guest($this->flow->challengeUrl());
    }
}
