<?php

declare(strict_types=1);

namespace Docs\Users\Factors;

use Docs\Users\Profile\ProfilePage;
use Halogen\Accounts\AppAuthentication;
use Halogen\Accounts\EmailAuthentication;
use Halogen\Accounts\MultiFactorAuthentication;
use Halogen\Panel;
use Halogen\React\React;

final class Snippets
{
    public static function app(): Panel
    {
        // #region users-and-access/mfa/turn-on
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->profile(ProfilePage::class)
            ->multiFactorAuthentication(
                MultiFactorAuthentication::make()
                    ->app(AppAuthentication::make()),
            );
        // #endregion users-and-access/mfa/turn-on
    }

    public static function required(): Panel
    {
        // #region users-and-access/mfa/required
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->profile(ProfilePage::class)
            ->multiFactorAuthentication(
                MultiFactorAuthentication::make()
                    ->app(AppAuthentication::make()->recoverable())
                    ->required(),
            );
        // #endregion users-and-access/mfa/required
    }

    public static function requiredForAdmins(): Panel
    {
        // #region users-and-access/mfa/1
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->profile(ProfilePage::class)
            ->multiFactorAuthentication(
                MultiFactorAuthentication::make()
                    ->app(AppAuthentication::make()->recoverable())
                    ->requiredFor('require-second-factor'),
            );
        // #endregion users-and-access/mfa/1
    }

    public static function brandName(): Panel
    {
        // #region users-and-access/mfa/brand-name
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->profile(ProfilePage::class)
            ->multiFactorAuthentication(
                MultiFactorAuthentication::make()
                    ->app(AppAuthentication::make()->brandName('Shop admin')),
            );
        // #endregion users-and-access/mfa/brand-name
    }

    public static function recoveryCodes(): Panel
    {
        // #region users-and-access/mfa/4
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->profile(ProfilePage::class)
            ->multiFactorAuthentication(
                MultiFactorAuthentication::make()
                    ->app(AppAuthentication::make()->recoverable()->recoveryCodeCount(10)),
            );
        // #endregion users-and-access/mfa/4
    }

    public static function keptCodes(): Panel
    {
        // #region users-and-access/mfa/without-recovery-code-regeneration
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->profile(ProfilePage::class)
            ->multiFactorAuthentication(
                MultiFactorAuthentication::make()
                    ->app(AppAuthentication::make()->recoverable()->withoutRecoveryCodeRegeneration()),
            );
        // #endregion users-and-access/mfa/without-recovery-code-regeneration
    }

    public static function email(): Panel
    {
        // #region users-and-access/mfa/code-expiry
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->profile(ProfilePage::class)
            ->multiFactorAuthentication(
                MultiFactorAuthentication::make()
                    ->email(EmailAuthentication::make()->codeExpiry(seconds: 10 * 60)),
            );
        // #endregion users-and-access/mfa/code-expiry
    }

    public static function passkeys(): Panel
    {
        // #region users-and-access/mfa/passkeys
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->profile(ProfilePage::class)
            ->multiFactorAuthentication(
                MultiFactorAuthentication::make()
                    ->passkeys(),
            );
        // #endregion users-and-access/mfa/passkeys
    }

    public static function passkeyLogin(): Panel
    {
        // #region users-and-access/mfa/passkey-login
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->profile(ProfilePage::class)
            ->multiFactorAuthentication(
                MultiFactorAuthentication::make()
                    ->passkeys(),
            )
            ->passkeyLogin();
        // #endregion users-and-access/mfa/passkey-login
    }

    public static function keyFobs(): Panel
    {
        // #region users-and-access/mfa/provider
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->profile(ProfilePage::class)
            ->multiFactorAuthentication(
                MultiFactorAuthentication::make()
                    ->app(AppAuthentication::make()->recoverable())
                    ->provider(KeyFobs::class),
            );
        // #endregion users-and-access/mfa/provider
    }
}
