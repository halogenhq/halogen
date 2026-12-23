<?php

declare(strict_types=1);

namespace App\Models;

use App\Enums\Role;
use Database\Factories\UserFactory;
use Halogen\Accounts\HasImpersonation;
use Halogen\Accounts\HasSocialLogin;
use Halogen\Accounts\MultiFactorAuthenticatable;
use Halogen\Accounts\SocialAccount;
use Illuminate\Contracts\Auth\MustVerifyEmail;
use Illuminate\Database\Eloquent\Attributes\Hidden;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Foundation\Auth\User as Authenticatable;
use Illuminate\Notifications\Notifiable;

#[Hidden(['password', 'remember_token'])]
final class User extends Authenticatable implements HasImpersonation, HasSocialLogin, MustVerifyEmail
{
    /** @use HasFactory<UserFactory> */
    use HasFactory, MultiFactorAuthenticatable, Notifiable;

    public function isAdmin(): bool
    {
        return $this->role === Role::Admin;
    }

    // #region users-and-access/social-login/3
    public static function findForSocialLogin(SocialAccount $account): ?self
    {
        return $account->verifiedEmail === null
            ? null
            : self::query()->where('email', $account->verifiedEmail)->first();
    }
    // #endregion users-and-access/social-login/3

    // #region users-and-access/impersonation/1
    public function canImpersonate(): bool
    {
        return $this->role === Role::Admin;
    }
    // #endregion users-and-access/impersonation/1

    // #region users-and-access/impersonation/can-be-impersonated
    public function canBeImpersonated(): bool
    {
        return $this->role === Role::Staff;
    }
    // #endregion users-and-access/impersonation/can-be-impersonated

    protected function casts(): array
    {
        return [
            'email_verified_at' => 'datetime',
            'password' => 'hashed',
            'role' => Role::class,
        ];
    }
}
