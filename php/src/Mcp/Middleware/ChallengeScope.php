<?php

declare(strict_types=1);

namespace Halogen\Mcp\Middleware;

use Closure;
use Halogen\Api\Challenge;
use Illuminate\Http\Request;
use Illuminate\Http\Response as TextResponse;
use Symfony\Component\HttpFoundation\Response;

/**
 * Answers a call whose token lacks a scope as RFC 6750 does, so that the client asks its user for it.
 *
 * @internal
 */
final class ChallengeScope
{
    private const string ATTRIBUTE = 'halogen.mcp.lacked_scope';

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $response = $next($request);
        $scope = $request->attributes->get(self::ATTRIBUTE);

        return is_string($scope) ? new TextResponse('', Response::HTTP_FORBIDDEN, ['WWW-Authenticate' => Challenge::ofScope($request, $scope)]) : $response;
    }

    public static function lacks(Request $request, string $scope): void
    {
        $request->attributes->set(self::ATTRIBUTE, $scope);
    }
}
