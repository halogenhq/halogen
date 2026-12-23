<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Firebase\JWT\JWT;
use Halogen\Ai\OAuth\Dns;
use Illuminate\Support\Facades\Http;
use LogicException;
use OpenSSLAsymmetricKey;

/**
 * An organization's identity provider for the tests of `identityProvider()`. It signs with an ES256 key of its own, and
 * Laravel's HTTP fake answers with that key at the address that the panel trusts:
 *
 *     $company = FakeIdentityProvider::make('https://acme.okta.example', 'acme-2026')->publishKeys('https://acme.okta.example/keys');
 *     $assertion = $company->idJag(['sub' => 'minh', 'email' => $minh->email, 'email_verified' => true, ...]);
 */
final class FakeIdentityProvider
{
    // One that the internet routes, since the panel fetches the keys from a public address alone.
    private const string ADDRESS = '93.184.215.14';

    private readonly OpenSSLAsymmetricKey $key;

    private function __construct(private readonly string $issuer, private readonly string $keyId)
    {
        $this->key = openssl_pkey_new(['private_key_type' => OPENSSL_KEYTYPE_EC, 'curve_name' => 'prime256v1']) ?: throw new LogicException('OpenSSL made no key: '.openssl_error_string());
    }

    /** @param string $keyId What its key is named in its JWK set. */
    public static function make(string $issuer, string $keyId): self
    {
        return new self($issuer, $keyId);
    }

    /** Has `Http::fake()` answer with the keys at the URL, whose host needs no DNS record. */
    public function publishKeys(string $url): self
    {
        app()->instance(Dns::class, new class(self::ADDRESS) extends Dns
        {
            public function __construct(private readonly string $address) {}

            public function isPinned(): bool
            {
                return true;
            }

            public function addresses(string $host): array
            {
                return [$this->address];
            }
        });
        Http::fake([$url => Http::response($this->jwkSet())]);

        return $this;
    }

    /** @return array{keys: list<array<string, string>>} */
    public function jwkSet(): array
    {
        /** @var array{ec: array{x: string, y: string}} $details */
        $details = openssl_pkey_get_details($this->key);
        [$x, $y] = array_map(fn (string $part): string => JWT::urlsafeB64Encode(str_pad($part, 32, "\0", STR_PAD_LEFT)), [$details['ec']['x'], $details['ec']['y']]);

        return ['keys' => [['kty' => 'EC', 'crv' => 'P-256', 'alg' => 'ES256', 'use' => 'sig', 'kid' => $this->keyId, 'x' => $x, 'y' => $y]]];
    }

    /**
     * The signed assertion of a user, which a client sends to the panel. Its `iss` is the provider's, unless the claims give
     * one.
     *
     * @param  array<string, mixed>  $claims  Such as `sub`, `email`, `email_verified`, `aud`, `client_id`, `scope`, `jti`, `iat` and `exp`.
     */
    public function idJag(array $claims): string
    {
        return JWT::encode(['iss' => $this->issuer, ...$claims], $this->key, 'ES256', $this->keyId, ['typ' => 'oauth-id-jag+jwt']);
    }
}
