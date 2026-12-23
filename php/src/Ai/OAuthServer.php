<?php

declare(strict_types=1);

namespace Halogen\Ai;

/**
 * A panel's OAuth 2.1 authorization server. An app such as Claude, or a script, sends a user to it, who chooses on the
 * consent page what the app may do as them, and it gets a token of an hour with a refresh token that rotates.
 *
 * Every client is public and sends PKCE. Its ID is the HTTPS URL of its Client ID Metadata Document, unless clients may
 * register.
 */
final class OAuthServer
{
    /** @internal */
    public private(set) bool $registersClients = false;

    /** @internal */
    public private(set) ?IdentityProvider $identityProvider = null;

    public static function make(): self
    {
        return new self;
    }

    /** Lets a client without a metadata document register itself, which anyone may ask for, ten times a minute from an address. */
    public function dynamicClientRegistration(): self
    {
        $this->registersClients = true;

        return $this;
    }

    /**
     * Lets the organization's identity provider give a client a token of the MCP server for a user, who sees no consent page.
     * The user is the one whom the provider named before, or whose verified email address it asserts. It needs
     * `firebase/php-jwt`, and null leaves it off.
     */
    public function identityProvider(?IdentityProvider $provider): self
    {
        $this->identityProvider = $provider;

        return $this;
    }
}
