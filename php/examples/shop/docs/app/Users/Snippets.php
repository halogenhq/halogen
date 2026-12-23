<?php

declare(strict_types=1);

namespace Docs\Users;

use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Docs\Users\Login\Notice\TeamLogin;
use Docs\Users\PasswordReset\ForgotPassword;
use Docs\Users\PasswordReset\NewPassword;
use Docs\Users\Profile\ProfilePage;
use Docs\Users\Registration\RegisterPage;
use Halogen\Panel;
use Halogen\React\React;

final class Snippets
{
    public static function accounts(): Panel
    {
        // #region users-and-access/index/1
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->passwordReset()
            ->profile(ProfilePage::class);
        // #endregion users-and-access/index/1
    }

    public static function hidden(): Panel
    {
        // #region users-and-access/login/without-revealable-passwords
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->withoutRevealablePasswords();
        // #endregion users-and-access/login/without-revealable-passwords
    }

    public static function ownLoginForm(): Panel
    {
        // #region users-and-access/login/customize-auth-pages-2
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->login(TeamLogin::class);
        // #endregion users-and-access/login/customize-auth-pages-2
    }

    public static function ownLoginPage(): Panel
    {
        // #region users-and-access/login/without-login
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->withoutLogin();
        // #endregion users-and-access/login/without-login
    }

    public static function passwordReset(): Panel
    {
        // #region users-and-access/password-reset/password-reset
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->passwordReset();
        // #endregion users-and-access/password-reset/password-reset
    }

    public static function passwordResetPages(): Panel
    {
        // #region users-and-access/password-reset/password-reset-pages
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->passwordResetPages(ForgotPassword::class, NewPassword::class);
        // #endregion users-and-access/password-reset/password-reset-pages
    }

    public static function registration(): Panel
    {
        // #region users-and-access/registration/3
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->registration(RegisterPage::class)
            ->emailVerification();
        // #endregion users-and-access/registration/3
    }

    public static function emailVerification(): Panel
    {
        // #region users-and-access/registration/email-verification-1
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->emailVerification();
        // #endregion users-and-access/registration/email-verification-1
    }

    public static function profile(): Panel
    {
        // #region users-and-access/profile/profile
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->profile(ProfilePage::class);
        // #endregion users-and-access/profile/profile
    }

    public static function passwordConfirmation(): Panel
    {
        // #region users-and-access/profile/password-confirmation-2
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->passwordConfirmation(seconds: 15 * 60);
        // #endregion users-and-access/profile/password-confirmation-2
    }

    public static function accountDeletion(): Panel
    {
        // #region users-and-access/profile/account-deletion
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->profile(ProfilePage::class)
            ->accountDeletion();
        // #endregion users-and-access/profile/account-deletion
    }

    public static function accountDeletionFor(): Panel
    {
        // #region users-and-access/profile/delete-account-panel
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->profile(ProfilePage::class)
            ->accountDeletionFor('deleteOwnAccount');
        // #endregion users-and-access/profile/delete-account-panel
    }

    public static function handOver(): Panel
    {
        // #region users-and-access/profile/hand-over-orders
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->profile(ProfilePage::class)
            ->accountDeletion()
            ->onAccountDeletion(function (User $user): void {
                $admin = User::query()->where('role', Role::Admin)->whereKeyNot($user->id)->firstOrFail();
                Order::query()->whereBelongsTo($user)->update(['user_id' => $admin->id]);
            });
        // #endregion users-and-access/profile/hand-over-orders
    }
}
