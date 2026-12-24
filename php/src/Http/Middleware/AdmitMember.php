<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Http\GuestAccess;
use Halogen\Http\PanelAccess;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final readonly class AdmitMember
{
    public function __construct(private PanelAccess $access, private GuestAccess $guests) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next, string $login): Response
    {
        $user = Auth::user();
        if ($user === null) {
            if (! $this->guests->admits($request)) {
                return GuestAccess::refuse($request, $login);
            }
            $request->attributes->set(GuestAccess::class, true);
            $response = $next($request);

            return $response->getStatusCode() === Response::HTTP_FORBIDDEN ? GuestAccess::refuse($request, $login) : $response;
        }
        $this->access->inspect($user)->authorize();

        return $next($request);
    }
}
