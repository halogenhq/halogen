<?php

declare(strict_types=1);

namespace Docs\Users\Company;

// #region users-and-access/company-login/emergency
use Halogen\Accounts\SocialProvider;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        $panel = Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->socialLogin([SocialProvider::make('okta')->label('Acme')->scopes(['groups'])]);

        return config('app.admin_password_login') === true ? $panel : $panel->withoutPasswordLogin();
    }
}
// #endregion users-and-access/company-login/emergency
