<?php

declare(strict_types=1);

namespace Halogen\Api\Middleware;

use Closure;
use Halogen\Api\Problems;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;
use Throwable;

/**
 * Answers a failure of an API call as problem details, whatever the client accepts.
 *
 * @internal
 */
final readonly class AnswerProblems
{
    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $request->headers->set('Accept', 'application/json');
        $response = $next($request);
        $exception = $response->exception ?? null;
        if (! $exception instanceof Throwable || $response->getStatusCode() < 400) {
            return $response;
        }

        return Problems::of($request, $response, $exception);
    }
}
