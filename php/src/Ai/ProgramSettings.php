<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Halogen\Action\ResourceAction;
use Halogen\Api\Api;
use Halogen\Mcp\Mcp;

/**
 * What a panel serves to programs, and the tokens that they sign in with.
 *
 * @internal
 */
final readonly class ProgramSettings
{
    public const int LONGEST_LIFETIME = 90;

    public function __construct(public ?Api $api = null, public bool $hasTokens = false, public int $maxTokenLifetime = self::LONGEST_LIFETIME, public ?OAuthServer $oauth = null, public ?Mcp $mcp = null) {}

    public function servesPrograms(): bool
    {
        return $this->servers() !== [];
    }

    /** Whether users have tokens or connected apps to see and to revoke. */
    public function keepAccess(): bool
    {
        return $this->hasTokens || $this->oauth !== null;
    }

    /** @return list<Server> */
    public function servers(): array
    {
        return array_values(array_filter([$this->mcp === null ? null : Server::Mcp, $this->api === null ? null : Server::Api]));
    }

    /** @return list<class-string<ResourceAction<*, *>>> Those of no resource, which the server opens. */
    public function actionsOf(Server $server): array
    {
        return match ($server) {
            Server::Mcp => $this->mcp->actions ?? [],
            Server::Api => $this->api->actions ?? [],
        };
    }
}
