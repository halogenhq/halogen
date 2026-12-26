<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Laravel\Socialite\Contracts\User;

/** The account that a user logged in with elsewhere. */
final readonly class SocialAccount
{
    /**
     * @param  string  $id  The provider's own, which stays when the user changes their address there.
     * @param  string|null  $verifiedEmail  Null for an address that the provider doesn't say it verified, which anyone could have typed.
     * @param  array<array-key, mixed>  $raw  All that the provider answered, such as the user's `groups`, as Socialite's `getRaw()` gives it.
     */
    public function __construct(public string $provider, public string $id, public ?string $name, public ?string $verifiedEmail, public array $raw = []) {}

    /** @internal */
    public static function of(string $provider, User $user): self
    {
        $raw = property_exists($user, 'user') && is_array($user->user) ? $user->user : [];
        // Socialite gives the address of a GitHub account only where it's the primary one and verified.
        $isVerified = $provider === 'github' || ($raw['email_verified'] ?? null) === true;
        /** @var mixed $id A provider may number its accounts, whatever the contract says. */
        $id = $user->getId();
        $email = $user->getEmail();

        return new self($provider, is_scalar($id) ? (string) $id : '', $user->getName(), $isVerified && $email !== '' ? $email : null, $raw);
    }
}
