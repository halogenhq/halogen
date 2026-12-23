<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Halogen\Ai\OAuth\AuthorizationServer;
use Halogen\PanelDefinition;
use SensitiveParameter;

/**
 * Whose program sends a token: a personal access token, or an OAuth token of the server that it calls.
 *
 * @internal
 */
final readonly class ProgramCredentials
{
    public function __construct(private PanelDefinition $panel, private AccessTokens $tokens, private AuthorizationServer $clients) {}

    /** @param list<string> $resources The URLs that a token for the called server names. */
    public function program(#[SensitiveParameter] string $bearer, array $resources): ?Program
    {
        $program = $this->tokens->authenticate($this->panel, $bearer);
        if ($program !== null || $this->panel->programs->oauth === null) {
            return $program;
        }
        $token = $this->clients->authenticate($bearer, $resources);
        $user = $token?->user()->find($this->panel);

        return $token?->client === null || $user === null ? null : new Program($user, $token->grant(), "client:{$token->oauth_client_id}", $token->client->name, $token->id);
    }
}
