<?php

declare(strict_types=1);

namespace Halogen\Api\Middleware;

use Closure;
use Halogen\Ai\ProgramCredentials;
use Halogen\Ai\ProgramEntry;
use Halogen\Ai\Server;
use Halogen\Ai\ServerAddress;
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
        $server = ($route->defaults['server'] ?? null) === 'mcp' ? Server::Mcp : Server::Api;
        $resources = [ServerAddress::called($request, ApiRoutes::root($request)), ...($server === Server::Mcp ? [$this->panel->serverUrl('mcp')] : [])];
        $program = $bearer === '' ? null : $this->credentials->program($bearer, $resources);
        if ($program === null) {
            throw Challenge::unauthorized($request, $bearer !== '');
        }
        $tenant = $route->originalParameter('tenant');
        $route->forgetParameter('tenant');

        return $this->entry->as($program, $server, $request, $tenant, $next);
    }
}
