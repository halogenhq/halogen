<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Accounts\IdleLogin;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * Goes on as a guest's request past the panel's limit.
 *
 * @internal
 */
final readonly class EndIdleLogin
{
    public function __construct(private IdleLogin $idle) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $acting = $this->idle->acting($request);
        if ($acting !== null) {
            $response = $next($request);
            $this->idle->startActing($request, $acting);

            return $response;
        }
        if (! $this->idle->check($request)) {
            return $next($request);
        }
        $request->attributes->set(self::class, true);
        $response = $next($request);
        // The next to log in here may be someone else.
        $request->session()->forget('url.intended');

        return $response;
    }
}
