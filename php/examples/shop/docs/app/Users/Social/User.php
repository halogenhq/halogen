<?php

declare(strict_types=1);

namespace Docs\Users\Social;

use Halogen\Accounts\HasSocialLogin;
use Halogen\Accounts\SocialAccount;
use Illuminate\Foundation\Auth\User as Authenticatable;

final class User extends Authenticatable implements HasSocialLogin
{
    // #region users-and-access/social-login/3
    public static function findForSocialLogin(SocialAccount $account): ?self
    {
        if ($account->verifiedEmail === null) {
            return null;
        }
        $user = self::query()->where('email', $account->verifiedEmail)->first();
        if ($user !== null && $user->email_verified_at === null) {
            $user->forceFill(['password' => null, 'email_verified_at' => now()])->save();
        }

        return $user;
    }
    // #endregion users-and-access/social-login/3
}
