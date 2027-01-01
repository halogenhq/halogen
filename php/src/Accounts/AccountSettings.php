<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Closure;
use Halogen\FormPage;
use Illuminate\Contracts\Auth\Authenticatable;

/**
 * What a panel offers of its users' accounts.
 *
 * @internal
 */
final readonly class AccountSettings
{
    /**
     * @param  class-string<Login>|null  $login  Null where the application's own page logs users in.
     * @param  class-string<RequestPasswordReset>|null  $requestPasswordReset
     * @param  class-string<ResetPassword>|null  $resetPassword
     * @param  class-string<Registration<*>>|null  $registration
     * @param  class-string<FormPage<*>>|null  $profile
     * @param  (Closure(Authenticatable): void)|null  $onDeletion
     * @param  list<SocialProvider>  $socialProviders
     * @param  (Closure(Authenticatable): string)|null  $userName
     * @param  (Closure(Authenticatable): ?string)|null  $userAvatar
     */
    public function __construct(
        public ?string $login = Login::class,
        public ?string $requestPasswordReset = null,
        public ?string $resetPassword = null,
        public ?string $registration = null,
        public bool $verifiesEmail = false,
        public ?string $profile = null,
        public ?int $confirmationSeconds = null,
        public ?int $idleSeconds = null,
        public ?int $lifetimeSeconds = null,
        public bool $deletesAccounts = false,
        public ?string $deletionAbility = null,
        public ?Closure $onDeletion = null,
        public ?Closure $userName = null,
        public ?Closure $userAvatar = null,
        public ?MultiFactorAuthentication $multiFactor = null,
        public string $loginField = 'email',
        public bool $hasPasskeyLogin = false,
        public bool $verifiesEmailChanges = false,
        public bool $impersonates = false,
        public bool $admitsGuests = false,
        public array $socialProviders = [],
        public bool $hasPasswordLogin = true,
        public bool $hasDevices = true,
        // Whether the user's ID in a row of the sessions' table can be no one else's.
        public bool $ownsSessions = true,
        // Longer than a password's hash takes to check.
        public int $timeboxMilliseconds = 500,
    ) {}

    /** A remembered login would outlast the panel's limits. */
    public function remembers(): bool
    {
        return $this->idleSeconds === null && $this->lifetimeSeconds === null;
    }

    public function resetsPasswords(): bool
    {
        return $this->requestPasswordReset !== null;
    }

    /** @return list<class-string<AccountPage<*>>> */
    public function pages(): array
    {
        return array_values(array_filter([$this->hasPasswordLogin ? $this->login : null, $this->requestPasswordReset, $this->resetPassword, $this->registration]));
    }
}
