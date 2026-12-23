<?php

declare(strict_types=1);

namespace Halogen\Api\Middleware;

use Closure;
use Halogen\Ai\ProgramCredentials;
use Halogen\Ai\ProgramEntry;
use Halogen\Api\ApiRoutes;
use Halogen\Api\Challenge;
use Illuminate\Http\Request;
use Illuminate\Routing\Route;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final readonly class AuthenticateProgram
{
    public function __construct(private ProgramCredentials $credentials, private ProgramEntry $entry) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $bearer = (string) $request->bearerToken();
        $program = $bearer === '' ? null : $this->credentials->program($bearer, url(ApiRoutes::root($request)));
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
