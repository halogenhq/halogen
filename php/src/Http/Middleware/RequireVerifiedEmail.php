<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Accounts\EmailVerification;
use Halogen\Http\Catalog;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final readonly class RequireVerifiedEmail
{
    public function __construct(private EmailVerification $verification) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        if (! $this->verification->holds(Auth::user())) {
            return $next($request);
        }
        abort_if($request->expectsJson(), Response::HTTP_FORBIDDEN, Catalog::current()->message('auth.email_verification.unverified'));

        return redirect()->guest($this->verification->promptUrl());
    }
}
