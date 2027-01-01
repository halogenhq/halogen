<?php

declare(strict_types=1);

namespace Docs\Users;

use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Docs\Users\Impersonation\TeamResource;
use Docs\Users\Login\Notice\TeamLogin;
use Docs\Users\PasswordReset\ForgotPassword;
use Docs\Users\PasswordReset\NewPassword;
use Docs\Users\Profile\ProfilePage;
use Docs\Users\Registration\RegisterPage;
use Halogen\Accounts\SocialProvider;
use Halogen\Panel;
use Halogen\React\React;
use Halogen\Schema\Icon;

final class Snippets
{
    public static function accounts(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/index/1
            ->passwordReset()
            ->profile(ProfilePage::class);
        // #endregion users-and-access/index/1
    }

    public static function hidden(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/login/without-revealable-passwords
            ->withoutRevealablePasswords();
        // #endregion users-and-access/login/without-revealable-passwords
    }

    public static function timebox(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/login/2
            ->timebox(800);
        // #endregion users-and-access/login/2
    }

    public static function idleTimeout(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/login/idle-timeout
            ->idleTimeout(15 * 60);
        // #endregion users-and-access/login/idle-timeout
    }

    public static function loginLifetime(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/login/login-lifetime
            ->loginLifetime(8 * 3600);
        // #endregion users-and-access/login/login-lifetime
    }

    public static function username(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/login/login-field
            ->loginField('username');
        // #endregion users-and-access/login/login-field
    }

    public static function socialLogin(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/social-login/1
            ->socialLogin([SocialProvider::make('github'), SocialProvider::make('google')]);
        // #endregion users-and-access/social-login/1
    }

    public static function socialButtons(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/social-login/4
            ->socialLogin([
                SocialProvider::make('google')->label('Shop account')->icon(Icon::KeyRound),
                SocialProvider::make('gitlab')->label('GitLab')->scopes(['read_api']),
            ]);
        // #endregion users-and-access/social-login/4
    }

    public static function accountChooser(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/social-login/parameters
            ->socialLogin([
                SocialProvider::make('google')->with(['prompt' => 'select_account']),
            ]);
        // #endregion users-and-access/social-login/parameters
    }

    public static function emailChange(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/profile/3
            ->profile(ProfilePage::class)
            ->emailChangeVerification();
        // #endregion users-and-access/profile/3
    }

    public static function impersonation(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/impersonation/panel
            ->impersonation()
            ->resources([TeamResource::class]);
        // #endregion users-and-access/impersonation/panel
    }

    public static function ownLoginForm(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/login/customize-auth-pages-2
            ->login(TeamLogin::class);
        // #endregion users-and-access/login/customize-auth-pages-2
    }

    public static function ownLoginPage(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/login/without-login
            ->withoutLogin();
        // #endregion users-and-access/login/without-login
    }

    public static function withoutPassword(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/login/without-password-login
            ->socialLogin([SocialProvider::make('github')])
            ->withoutPasswordLogin();
        // #endregion users-and-access/login/without-password-login
    }

    public static function companyLogin(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/company-login/panel
            ->socialLogin([SocialProvider::make('okta')->label('Acme')->scopes(['groups'])])
            ->withoutPasswordLogin();
        // #endregion users-and-access/company-login/panel
    }

    public static function passwordReset(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/password-reset/password-reset
            ->passwordReset();
        // #endregion users-and-access/password-reset/password-reset
    }

    public static function passwordResetPages(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/password-reset/password-reset-pages
            ->passwordResetPages(ForgotPassword::class, NewPassword::class);
        // #endregion users-and-access/password-reset/password-reset-pages
    }

    public static function registration(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/registration/3
            ->registration(RegisterPage::class)
            ->emailVerification();
        // #endregion users-and-access/registration/3
    }

    public static function emailVerification(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/registration/email-verification-1
            ->emailVerification();
        // #endregion users-and-access/registration/email-verification-1
    }

    public static function profile(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/profile/profile
            ->profile(ProfilePage::class);
        // #endregion users-and-access/profile/profile
    }

    public static function passwordConfirmation(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/profile/password-confirmation-2
            ->passwordConfirmation(seconds: 15 * 60);
        // #endregion users-and-access/profile/password-confirmation-2
    }

    public static function withoutDevices(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/profile/without-devices
            ->profile(ProfilePage::class)
            ->withoutDevices();
        // #endregion users-and-access/profile/without-devices
    }

    public static function accountDeletion(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/profile/account-deletion
            ->profile(ProfilePage::class)
            ->accountDeletion();
        // #endregion users-and-access/profile/account-deletion
    }

    public static function accountDeletionFor(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/profile/delete-account-panel
            ->profile(ProfilePage::class)
            ->accountDeletionFor('deleteOwnAccount');
        // #endregion users-and-access/profile/delete-account-panel
    }

    public static function handOver(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/profile/hand-over-orders
            ->profile(ProfilePage::class)
            ->accountDeletion()
            ->onAccountDeletion(function (User $user): void {
                $admin = User::query()->where('role', Role::Admin)->whereKeyNot($user->id)->firstOrFail();
                Order::query()->whereBelongsTo($user)->update(['user_id' => $admin->id]);
            });
        // #endregion users-and-access/profile/hand-over-orders
    }
}
