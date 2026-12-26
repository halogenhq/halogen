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
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/mfa/turn-on
            ->profile(ProfilePage::class)
            ->multiFactorAuthentication(
                MultiFactorAuthentication::make()
                    ->app(AppAuthentication::make()),
            );
        // #endregion users-and-access/mfa/turn-on
    }

    public static function required(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/mfa/required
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
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/mfa/1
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
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/mfa/brand-name
            ->profile(ProfilePage::class)
            ->multiFactorAuthentication(
                MultiFactorAuthentication::make()
                    ->app(AppAuthentication::make()->brandName('Shop admin')),
            );
        // #endregion users-and-access/mfa/brand-name
    }

    public static function recoveryCodes(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/mfa/4
            ->profile(ProfilePage::class)
            ->multiFactorAuthentication(
                MultiFactorAuthentication::make()
                    ->app(AppAuthentication::make()->recoverable()->recoveryCodeCount(10)),
            );
        // #endregion users-and-access/mfa/4
    }

    public static function keptCodes(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/mfa/without-recovery-code-regeneration
            ->profile(ProfilePage::class)
            ->multiFactorAuthentication(
                MultiFactorAuthentication::make()
                    ->app(AppAuthentication::make()->recoverable()->withoutRecoveryCodeRegeneration()),
            );
        // #endregion users-and-access/mfa/without-recovery-code-regeneration
    }

    public static function email(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/mfa/code-expiry
            ->profile(ProfilePage::class)
            ->multiFactorAuthentication(
                MultiFactorAuthentication::make()
                    ->email(EmailAuthentication::make()->codeExpiry(seconds: 10 * 60)),
            );
        // #endregion users-and-access/mfa/code-expiry
    }

    public static function passkeys(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/mfa/passkeys
            ->profile(ProfilePage::class)
            ->multiFactorAuthentication(
                MultiFactorAuthentication::make()
                    ->passkeys(),
            );
        // #endregion users-and-access/mfa/passkeys
    }

    public static function passkeyLogin(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/mfa/passkey-login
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
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region users-and-access/mfa/provider
            ->profile(ProfilePage::class)
            ->multiFactorAuthentication(
                MultiFactorAuthentication::make()
                    ->app(AppAuthentication::make()->recoverable())
                    ->provider(KeyFobs::class),
            );
        // #endregion users-and-access/mfa/provider
    }
}
