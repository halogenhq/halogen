<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Illuminate\Contracts\Auth\Authenticatable;

/** The user of a panel with `socialLogin()`. */
interface HasSocialLogin
{
    /** The user whom the account logs in, or null. Match its provider and ID, or an address that the provider verified. */
    public static function findForSocialLogin(SocialAccount $account): ?Authenticatable;
}
