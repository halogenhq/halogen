<?php

declare(strict_types=1);

namespace Halogen\Api\Middleware;

use Closure;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\ProgramEntry;
use Halogen\Api\Challenge;
use Halogen\PanelDefinition;
use Illuminate\Http\Request;
use Illuminate\Routing\Route;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final readonly class AuthenticateProgram
{
    public function __construct(private PanelDefinition $panel, private AccessTokens $tokens, private ProgramEntry $entry) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $bearer = (string) $request->bearerToken();
        $program = $bearer === '' ? null : $this->tokens->authenticate($this->panel, $bearer);
        if ($program === null) {
            throw Challenge::unauthorized($request, $bearer !== '');
        }
        $route = $request->route();
        abort_unless($route instanceof Route, Response::HTTP_NOT_FOUND);
        $tenant = $route->originalParameter('tenant');
        $route->forgetParameter('tenant');

        return $this->entry->as($program, $request, $tenant, $next);
    }
}
