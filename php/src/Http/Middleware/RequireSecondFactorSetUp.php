<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Accounts\MultiFactor\SecondFactors;
use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Symfony\Component\HttpFoundation\Response;

/**
 * Sends a user to set up the second factor that the panel requires of them.
 *
 * @internal
 */
final readonly class RequireSecondFactorSetUp
{
    public function __construct(private SecondFactors $factors, private PanelDefinition $panel) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $user = Auth::user();
        if ($user === null || ! $this->factors->awaitsSetUp($user)) {
            return $next($request);
        }
        abort_if($request->expectsJson(), Response::HTTP_FORBIDDEN, Catalog::current()->message('auth.multi_factor.set_up.required'));

        return redirect()->guest($this->panel->url('multi-factor-authentication/set-up'));
    }
}
