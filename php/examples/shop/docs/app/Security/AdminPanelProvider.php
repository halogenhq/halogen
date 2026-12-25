<?php

declare(strict_types=1);

namespace Docs\Security;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Security\Directive;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region test-and-deploy/security/csp-1
            ->contentSecurityPolicy(Directive::ImgSrc, ['https://cdn.shop.example.com']);
        // #endregion test-and-deploy/security/csp-1
    }
}
