<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use DomainException;
use Firebase\JWT\JWK;
use Firebase\JWT\JWT;
use Firebase\JWT\JWTExceptionWithPayloadInterface;
use Halogen\Ai\Grant;
use Halogen\Ai\IdentityProvider;
use Halogen\PanelDefinition;
use Halogen\Schema\AiScope;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Date;
use InvalidArgumentException;
use RuntimeException;
use SensitiveParameter;
use stdClass;
use Throwable;
use UnexpectedValueException;

/**
 * Checks an Identity Assertion JWT Authorization Grant (draft-ietf-oauth-identity-assertion-authz-grant), which the
 * provider signs for one user, one client and this server.
 *
 * @internal
 */
final readonly class Assertions
{
    private const string TYPE = 'oauth-id-jag+jwt';

    private const int LEEWAY = 60;

    private const int LONGEST = 3600;

    private const int MOST_OF_KEYS = 64 * 1024;

    // A new key goes through, and a forged kid can't hammer the provider.
    private const int REFRESH = 60;

    // The curve of an elliptic key, whose signature the library would otherwise verify under another algorithm's name.
    private const array KINDS = ['RS' => ['RSA', null], 'PS' => ['RSA', null], 'ES256' => ['EC', 'P-256'], 'ES384' => ['EC', 'P-384'], 'EdDSA' => ['OKP', 'Ed25519']];

    public function __construct(private PanelDefinition $panel, private PublicFetch $fetch) {}

    /**
     * Accepts an assertion once.
     *
     * @throws OAuthError
     */
    public function accept(IdentityProvider $provider, Client $client, #[SensitiveParameter] string $jwt): Assertion
    {
        $header = self::part($jwt, 0);
        $algorithm = $header->alg ?? null;
        if ($header === null || ! is_string($algorithm) || isset($header->crit)) {
            throw OAuthError::grant('the assertion isn\'t a JWT');
        }
        if (! in_array($algorithm, $provider->algorithms, true)) {
            throw OAuthError::grant('the assertion\'s algorithm isn\'t one that the issuer is allowed');
        }
        // RFC 7515 lets typ leave out application/, and compares it without case.
        $type = $header->typ ?? null;
        if (! is_string($type) || preg_replace('~^application/~', '', strtolower($type)) !== self::TYPE) {
            throw OAuthError::grant('the assertion\'s typ isn\'t '.self::TYPE);
        }
        $kid = is_string($header->kid ?? null) ? $header->kid : null;
        $keys = self::candidates($this->keys($provider, false), $algorithm, $kid);
        if ($keys === []) {
            $keys = self::candidates($this->keys($provider, true), $algorithm, $kid);
        }
        $claims = self::verified($jwt, $keys, $algorithm) ?? throw OAuthError::grant('no key of the issuer\'s verifies the assertion');
        $assertion = $this->check($provider, $client, $claims);
        // Last, so that an assertion that fails another check doesn't use up its jti.
        $id = is_string($claims->jti ?? null) ? $claims->jti : '';
        $seconds = (is_int($claims->exp ?? null) ? $claims->exp : 0) - Date::now()->getTimestamp() + self::LEEWAY;
        if (! Cache::add('halogen.oauth.assertion:'.Secret::hash("{$provider->issuer}\n{$id}"), true, max(1, $seconds))) {
            throw OAuthError::grant('the assertion was already used');
        }

        return $assertion;
    }

    /** What it says of its issuer, unverified, for the event of its refusal alone. */
    public static function namedIssuer(#[SensitiveParameter] string $jwt): string
    {
        $issuer = self::part($jwt, 1)->iss ?? null;

        return is_string($issuer) ? mb_substr($issuer, 0, 255) : '';
    }

    /** @throws OAuthError */
    private function check(IdentityProvider $provider, Client $client, stdClass $claims): Assertion
    {
        $texts = array_map(fn (string $name): mixed => $claims->{$name} ?? null, ['iss', 'sub', 'client_id', 'jti']);
        [$audience, $resource] = [self::single($claims->aud ?? null), self::single($claims->resource ?? null)];
        [$expires, $issued, $starts] = [$claims->exp ?? null, $claims->iat ?? null, $claims->nbf ?? null];
        [$scope, $tenant, $email] = [$claims->scope ?? null, $claims->tenant ?? null, $claims->email ?? null];
        if (array_filter($texts, is_string(...)) !== $texts || $audience === null || ! is_int($expires) || ! is_int($issued) || $starts !== null && ! is_int($starts)
            || $scope !== null && ! is_string($scope) || $tenant !== null && ! is_string($tenant) || $email !== null && ! is_string($email) || isset($claims->resource) && $resource === null) {
            throw OAuthError::grant('the assertion\'s claims are malformed');
        }
        /** @var array{string, string, string, string} $texts */
        [$issuer, $subject, $for, $id] = $texts;
        $now = Date::now()->getTimestamp();
        $latest = $now + self::LEEWAY;
        $problem = match (true) {
            $issuer !== $provider->issuer => 'the assertion\'s issuer isn\'t the trusted one',
            $audience !== $this->panel->serverUrl() => 'the assertion\'s audience isn\'t this authorization server alone',
            $provider->tenant !== null && $tenant !== $provider->tenant => 'the assertion\'s tenant isn\'t the trusted one',
            $for !== $client->client_id => 'the assertion is for another client',
            $expires + self::LEEWAY <= $now => 'the assertion expired',
            $expires > $latest + self::LONGEST => 'the assertion is valid for longer than an hour',
            $issued > $latest || $starts !== null && $starts > $latest => 'the assertion isn\'t valid yet',
            $id === '' || $subject === '' => 'the assertion has no jti or no subject',
            $resource !== null && $resource !== $this->panel->serverUrl('mcp') => 'the assertion is for another resource',
            default => null,
        };
        if ($problem !== null) {
            throw OAuthError::grant($problem);
        }

        // An address that the provider didn't verify may belong to anyone, so it links no account.
        return new Assertion($issuer, $tenant, $subject, ($claims->email_verified ?? null) === true ? $email : null, self::grant($scope));
    }

    /**
     * The provider's other scopes are dropped.
     *
     * @throws OAuthError
     */
    private static function grant(?string $scope): Grant
    {
        if ($scope === null) {
            return Grant::make(AiScope::Read);
        }
        $known = array_values(array_filter(explode(' ', $scope), fn (string $one): bool => Grant::parse([$one]) !== null));

        return Grant::parse($known) ?? throw OAuthError::make('invalid_scope', 'none of the assertion\'s scopes is one of the panel\'s');
    }

    /**
     * The claims that one of the keys signed. The library's own word on their times comes after the signature, and `check`
     * has the last one, by the application's clock.
     *
     * @param  list<array<string, mixed>>  $keys
     */
    private static function verified(#[SensitiveParameter] string $jwt, array $keys, string $algorithm): ?stdClass
    {
        foreach ($keys as $jwk) {
            try {
                $key = JWK::parseKey($jwk, $algorithm);
                if ($key !== null) {
                    return JWT::decode($jwt, $key);
                }
            } catch (JWTExceptionWithPayloadInterface $verified) {
                $claims = $verified->getPayload();

                return $claims instanceof stdClass ? $claims : null;
            } catch (UnexpectedValueException|DomainException|InvalidArgumentException) {
                // Another key may do.
            }
        }

        return null;
    }

    /**
     * The key that the kid names, or each that may verify a signature of the algorithm.
     *
     * @param  list<array<string, mixed>>  $keys
     * @return list<array<string, mixed>>
     */
    private static function candidates(array $keys, string $algorithm, ?string $kid): array
    {
        [$type, $curve] = self::KINDS[$algorithm] ?? self::KINDS[substr($algorithm, 0, 2)] ?? ['', null];

        return array_values(array_filter($keys, fn (array $key): bool => ($key['kty'] ?? null) === $type
            && ($curve === null || ($key['crv'] ?? null) === $curve)
            && ($kid === null || ($key['kid'] ?? null) === $kid)
            && ($key['use'] ?? 'sig') === 'sig'
            && (! isset($key['key_ops']) || is_array($key['key_ops']) && in_array('verify', $key['key_ops'], true))
            && ($key['alg'] ?? $algorithm) === $algorithm));
    }

    /**
     * @return list<array<string, mixed>>
     *
     * @throws OAuthError
     */
    private function keys(IdentityProvider $provider, bool $refresh): array
    {
        $name = Secret::hash($provider->jwksUri);
        $cached = Cache::get("halogen.oauth.jwks:{$name}");
        if (is_array($cached) && (! $refresh || ! Cache::add("halogen.oauth.jwks:{$name}:refreshed", true, self::REFRESH))) {
            /** @var list<array<string, mixed>> */
            return $cached;
        }
        try {
            ['body' => $document, 'fresh' => $fresh] = $this->fetch->json($provider->jwksUri, self::MOST_OF_KEYS);
        } catch (FetchUnavailable $unavailable) {
            report($unavailable);

            throw OAuthError::make('temporarily_unavailable', "the identity provider's keys can't be fetched: {$unavailable->getMessage()}");
        } catch (FetchRefused $refused) {
            throw new RuntimeException("The identity provider serves no JWK set: {$refused->getMessage()}.", previous: $refused);
        }
        $keys = is_array($document['keys'] ?? null) ? array_values(array_filter($document['keys'], is_array(...))) : throw new RuntimeException("[{$provider->jwksUri}] serves no JWK set.");
        Cache::put("halogen.oauth.jwks:{$name}", $keys, $fresh);

        /** @var list<array<string, mixed>> */
        return $keys;
    }

    private static function part(#[SensitiveParameter] string $jwt, int $at): ?stdClass
    {
        $parts = explode('.', $jwt);
        try {
            $part = count($parts) === 3 ? JWT::jsonDecode(JWT::urlsafeB64Decode($parts[$at])) : null;
        } catch (Throwable) {
            return null;
        }

        return $part instanceof stdClass ? $part : null;
    }

    /** A claim that is one string, or a list of one. */
    private static function single(mixed $claim): ?string
    {
        $claim = is_array($claim) && count($claim) === 1 ? reset($claim) : $claim;

        return is_string($claim) ? $claim : null;
    }
}
