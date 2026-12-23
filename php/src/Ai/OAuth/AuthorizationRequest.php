<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Halogen\Ai\Grant;

/**
 * An authorization request that was checked, which waits in the cache while the user reads the consent page.
 *
 * @internal
 */
final readonly class AuthorizationRequest
{
    public function __construct(
        public string $clientId,
        public string $redirectUri,
        public string $codeChallenge,
        public Grant $grant,
        public string $resource,
        public string $state,
    ) {}

    /**
     * OAuth 2.1's request with PKCE and RFC 8707's resource. The client hears of its error at the redirect URI.
     *
     * @param  list<string>  $resources  The URLs of the servers that the user reaches.
     *
     * @throws OAuthError
     */
    public static function check(Parameters $asked, Client $client, string $redirectUri, array $resources): self
    {
        [$challenge, $resource, $scope] = [$asked->get('code_challenge'), rtrim($asked->get('resource'), '/'), $asked->get('scope')];
        match (true) {
            $asked->get('response_type') !== 'code' => throw OAuthError::make('unsupported_response_type', 'the server issues authorization codes alone'),
            $challenge === '' => throw OAuthError::request('the request has no PKCE `code_challenge`'),
            $asked->get('code_challenge_method') !== 'S256' => throw OAuthError::request('the `code_challenge_method` must be `S256`'),
            ! self::isPkce($challenge) => throw OAuthError::request('the `code_challenge` is malformed'),
            $resource === '' => throw OAuthError::target('the request has no `resource`'),
            ! in_array($resource, $resources, true) => throw OAuthError::target('the `resource` is neither this panel\'s MCP server nor its API at a URL that you reach'),
            default => null,
        };

        return new self($client->client_id, $redirectUri, $challenge, self::grant($scope === '' ? 'read' : $scope), $resource, $asked->get('state'));
    }

    /** @throws OAuthError */
    public static function grant(string $scope): Grant
    {
        return Grant::parse(array_values(array_filter(explode(' ', $scope), fn (string $one): bool => $one !== '')))
            ?? throw OAuthError::make('invalid_scope', 'the `scope` names a scope that the panel doesn\'t have');
    }

    public static function verifies(string $challenge, string $verifier): bool
    {
        return self::isPkce($verifier) && hash_equals($challenge, rtrim(strtr(base64_encode(hash('sha256', $verifier, true)), '+/', '-_'), '='));
    }

    /** @return array{clientId: string, redirectUri: string, codeChallenge: string, grant: list<string>, resource: string, state: string} */
    public function toArray(): array
    {
        return ['clientId' => $this->clientId, 'redirectUri' => $this->redirectUri, 'codeChallenge' => $this->codeChallenge, 'grant' => $this->grant->abilities(), 'resource' => $this->resource, 'state' => $this->state];
    }

    /** @param array{clientId: string, redirectUri: string, codeChallenge: string, grant: list<string>, resource: string, state: string} $kept */
    public static function fromArray(array $kept): self
    {
        return new self(...[...$kept, 'grant' => self::grant(implode(' ', $kept['grant']))]);
    }

    // RFC 7636's 43 to 128 unreserved characters.
    private static function isPkce(string $value): bool
    {
        return preg_match('/^[A-Za-z0-9\-._~]{43,128}$/D', $value) === 1;
    }
}
