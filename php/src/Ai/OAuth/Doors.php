<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Halogen\Ai\Server;
use Halogen\PanelDefinition;
use Halogen\Tenancy\Membership;
use Illuminate\Contracts\Auth\Authenticatable;

/** @internal */
final readonly class Doors
{
    public function __construct(private PanelDefinition $panel, private Membership $membership) {}

    /** @return list<Door> */
    public function of(Authenticatable $user): array
    {
        $tenants = $this->panel->tenant === null ? [] : $this->membership->tenants($user);
        $doors = [];
        foreach ($this->panel->programs->servers() as $server) {
            // The API of a panel with tenants answers under them alone. A token for the MCP server's own URL works under each.
            if ($this->panel->tenant === null || $server === Server::Mcp) {
                $doors[] = new Door($this->panel->serverUrl($server->value), $server, null);
            }
            foreach ($tenants as $tenant) {
                $key = $tenant->getRouteKey();
                if (is_scalar($key)) {
                    $doors[] = new Door($this->panel->serverUrl(rawurlencode((string) $key)."/{$server->value}"), $server, $tenant);
                }
            }
        }

        return $doors;
    }

    /** The door at the URL, which a request names with or without the slash at its end. */
    public function at(Authenticatable $user, string $url): ?Door
    {
        return array_find($this->of($user), fn (Door $door): bool => $door->url === rtrim($url, '/'));
    }

    public function serverOf(string $resource): ?Server
    {
        return array_find($this->panel->programs->servers(), fn (Server $server): bool => str_ends_with($resource, "/{$server->value}"));
    }
}
