<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Harbour;

use Halogen\Accounts\HasImpersonation;
use Halogen\Accounts\HasSocialLogin;
use Halogen\Accounts\MultiFactorAuthenticatable;
use Halogen\Accounts\SocialAccount;
use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Contracts\Auth\MustVerifyEmail;
use Illuminate\Database\Eloquent\Attributes\Table;

#[Table('users')]
final class Sailor extends User implements HasImpersonation, HasSocialLogin, MustVerifyEmail
{
    use MultiFactorAuthenticatable;

    /** @param array<string, mixed> $with */
    public static function join(string $name = 'ada', array $with = []): self
    {
        $sailor = new self;
        $sailor->forceFill(['name' => $name, 'email' => "{$name}@example.com", 'password' => 'secret-password', 'email_verified_at' => now(), ...$with])->save();

        return $sailor->refresh();
    }

    public static function findForSocialLogin(SocialAccount $account): ?self
    {
        return $account->verifiedEmail === null ? null : self::query()->where('email', $account->verifiedEmail)->first();
    }

    public function canImpersonate(): bool
    {
        return $this->role === 'admin';
    }

    public function canBeImpersonated(): bool
    {
        return ! $this->canImpersonate();
    }
}
