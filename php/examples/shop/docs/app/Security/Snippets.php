<?php

declare(strict_types=1);

namespace Docs\Security;

use Halogen\Panel;
use Halogen\React\React;
use Halogen\Security\Directive;

final class Snippets
{
    public static function logged(): Panel
    {
        // #region test-and-deploy/security/csp-4
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->contentSecurityPolicy(Directive::ImgSrc, ['https://cdn.shop.example.com'])
            ->contentSecurityPolicyReportToPanel();
        // #endregion test-and-deploy/security/csp-4
    }

    public static function collected(): Panel
    {
        // #region production/security/report-to
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->contentSecurityPolicyReportTo('https://reports.example.com/csp');
        // #endregion production/security/report-to
    }

    public static function trial(): Panel
    {
        // #region test-and-deploy/security/csp-5
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->contentSecurityPolicyReportOnly()
            ->contentSecurityPolicyReportToPanel();
        // #endregion test-and-deploy/security/csp-5
    }

    public static function uploads(): Panel
    {
        // #region test-and-deploy/workers/files-5
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->maxPendingUploadBytes(200 * 1024 * 1024);
        // #endregion test-and-deploy/workers/files-5
    }
}
