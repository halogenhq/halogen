<?php

declare(strict_types=1);

namespace Halogen\Ai;

use InvalidArgumentException;

/**
 * An organization's identity provider, whose signed assertion gives a client a token for one of its users without the
 * consent page (Enterprise-Managed Authorization). Take it from your configuration.
 */
final class IdentityProvider
{
    private const array ALGORITHMS = ['RS256', 'RS384', 'RS512', 'PS256', 'ES256', 'ES384', 'EdDSA'];

    /**
     * @internal
     *
     * @var list<string>
     */
    public private(set) array $algorithms = ['RS256', 'ES256'];

    /** @internal */
    public private(set) ?string $tenant = null;

    private function __construct(public readonly string $issuer, public readonly string $jwksUri) {}

    /**
     * @param  string  $issuer  As its assertions name it in `iss`, such as `https://acme.okta.com`.
     * @param  string  $jwksUri  The HTTPS URL of its public keys.
     */
    public static function make(string $issuer, string $jwksUri): self
    {
        if ($issuer === '' || ! str_starts_with($jwksUri, 'https://')) {
            throw new InvalidArgumentException('An identity provider needs its issuer and the HTTPS URL of its keys.');
        }

        return new self($issuer, $jwksUri);
    }

    /** The asymmetric algorithms that it signs with, in place of RS256 and ES256. */
    public function algorithms(string $algorithm, string ...$others): self
    {
        $algorithms = [$algorithm, ...array_values($others)];
        $unknown = array_diff($algorithms, self::ALGORITHMS);
        if ($unknown !== []) {
            throw new InvalidArgumentException('An identity provider signs with '.implode(', ', self::ALGORITHMS).', and not ['.implode(', ', $unknown).'].');
        }
        $this->algorithms = $algorithms;

        return $this;
    }

    /** The tenant of an issuer that serves many organizations. Without it, name none of a shared issuer: any tenant's users would match. */
    public function tenant(string $tenant): self
    {
        $this->tenant = $tenant;

        return $this;
    }
}
