<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use LogicException;

/**
 * The second factors that a panel's users may add to their password on their profile. The users' model uses
 * {@see MultiFactorAuthenticatable}, which lists the columns that hold them.
 *
 *     ->multiFactorAuthentication(MultiFactorAuthentication::make()
 *         ->app(AppAuthentication::make()->recoverable())
 *         ->email(EmailAuthentication::make())
 *         ->passkeys()
 *         ->requiredFor('require-multi-factor-authentication'))
 *
 * The challenge offers them in the order that they are added.
 */
final class MultiFactorAuthentication
{
    /** @internal */
    public private(set) ?AppAuthentication $app = null;

    /** @internal */
    public private(set) ?EmailAuthentication $email = null;

    /** @internal */
    public private(set) bool $hasPasskeys = false;

    /** @internal */
    public private(set) bool $isRequired = false;

    /** @internal */
    public private(set) ?string $ability = null;

    /**
     * @internal
     *
     * @var list<'app'|'email'|'passkey'|class-string<MultiFactorAuthenticationProvider>>
     */
    public private(set) array $order = [];

    private function __construct() {}

    public static function make(): self
    {
        return new self;
    }

    /** The codes of an authenticator app. */
    public function app(AppAuthentication $app): self
    {
        $this->app = $app;

        return $this->add('app');
    }

    /** A code by email at each login. */
    public function email(EmailAuthentication $email): self
    {
        $this->email = $email;

        return $this->add('email');
    }

    /**
     * Fingerprints, faces and security keys, through WebAuthn. They need `composer require web-auth/webauthn-lib` and an
     * `app.url` whose host is a domain, which each passkey belongs to.
     */
    public function passkeys(): self
    {
        $this->hasPasskeys = true;

        return $this->add('passkey');
    }

    /** @param class-string<MultiFactorAuthenticationProvider> $provider One of the application's own, such as codes by text message. */
    public function provider(string $provider): self
    {
        return $this->add($provider);
    }

    /** Sends each user without a second factor to set one up before they go on. */
    public function required(): self
    {
        $this->isRequired = true;

        return $this;
    }

    /** Requires a second factor of those whom the ability allows. */
    public function requiredFor(string $ability): self
    {
        $this->ability = $ability;

        return $this;
    }

    /** @param 'app'|'email'|'passkey'|class-string<MultiFactorAuthenticationProvider> $factor */
    private function add(string $factor): self
    {
        if (in_array($factor, $this->order, true)) {
            throw new LogicException("Multi-factor authentication has [{$factor}] already.");
        }
        $this->order[] = $factor;

        return $this;
    }
}
