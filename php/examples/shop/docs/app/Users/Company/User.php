<?php

declare(strict_types=1);

namespace Docs\Users\Company;

use App\Enums\Role;
use Halogen\Accounts\HasSocialLogin;
use Halogen\Accounts\SocialAccount;
use Illuminate\Foundation\Auth\User as Authenticatable;
use Illuminate\Support\Str;

/** @property string|null $okta_id */
final class User extends Authenticatable implements HasSocialLogin
{
    protected function casts(): array
    {
        return ['role' => Role::class];
    }

    // #region users-and-access/company-login/groups
    public static function findForSocialLogin(SocialAccount $account): ?self
    {
        $groups = (array) ($account->raw['groups'] ?? []);
        $role = match (true) {
            in_array('shop-admins', $groups, true) => Role::Admin,
            in_array('shop-staff', $groups, true) => Role::Staff,
            default => null,
        };
        if ($role === null) {
            return null;
        }

        $user = self::query()->where('okta_id', $account->id)->first();
        if ($user === null) {
            if ($account->verifiedEmail === null) {
                return null;
            }
            $email = Str::lower($account->verifiedEmail);
            $user = self::query()->where('email', $email)->first() ?? new self;
            if ($user->okta_id !== null) {
                return null;
            }
            if ($user->email_verified_at === null) {
                $user->forceFill(['password' => null, 'email_verified_at' => now()]);
            }
            $user->forceFill(['name' => $account->name ?? $email, 'email' => $email, 'okta_id' => $account->id]);
        }
        $user->forceFill(['role' => $role])->save();

        return $user;
    }
    // #endregion users-and-access/company-login/groups
}
