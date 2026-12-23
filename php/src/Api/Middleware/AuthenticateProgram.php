<?php

declare(strict_types=1);

namespace Halogen\Api\Middleware;

use Closure;
use Halogen\Ai\ProgramCredentials;
use Halogen\Ai\ProgramEntry;
use Halogen\Api\ApiRoutes;
use Halogen\Api\Challenge;
use Halogen\PanelDefinition;
use Illuminate\Http\Request;
use Illuminate\Routing\Route;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final readonly class AuthenticateProgram
{
    public function __construct(private PanelDefinition $panel, private ProgramCredentials $credentials, private ProgramEntry $entry) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $bearer = (string) $request->bearerToken();
        $route = $request->route();
        abort_unless($route instanceof Route, Response::HTTP_NOT_FOUND);
        // A client that connected at the panel's own MCP server works in each tenant that its grant covers.
        $resources = [url(ApiRoutes::root($request)), ...(($route->defaults['server'] ?? null) === 'mcp' ? [$this->panel->url('mcp')] : [])];
        $program = $bearer === '' ? null : $this->credentials->program($bearer, $resources);
        if ($program === null) {
            throw Challenge::unauthorized($request, $bearer !== '');
        }
        $tenant = $route->originalParameter('tenant');
        $route->forgetParameter('tenant');

        return $this->entry->as($program, $request, $tenant, $next);
    }
}
