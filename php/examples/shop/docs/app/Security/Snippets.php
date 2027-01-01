<?php

declare(strict_types=1);

namespace Docs\Security;

use Halogen\Panel;
use Halogen\React\React;
use Halogen\Security\Directive;

final class Snippets
{
    public static function network(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region production/security/network
            ->middleware([OnlyFromTheShop::class]);
        // #endregion production/security/network
    }

    public static function logged(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region test-and-deploy/security/csp-4
            ->contentSecurityPolicy(Directive::ImgSrc, ['https://cdn.shop.example.com'])
            ->contentSecurityPolicyReportToPanel();
        // #endregion test-and-deploy/security/csp-4
    }

    public static function disk(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region production/security/disk
            ->contentSecurityPolicyDisk('s3');
        // #endregion production/security/disk
    }

    public static function collected(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region production/security/report-to
            ->contentSecurityPolicyReportTo('https://reports.example.com/csp');
        // #endregion production/security/report-to
    }

    public static function trial(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region test-and-deploy/security/csp-5
            ->contentSecurityPolicyReportOnly()
            ->contentSecurityPolicyReportToPanel();
        // #endregion test-and-deploy/security/csp-5
    }

    public static function uploads(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region test-and-deploy/workers/files-5
            ->maxPendingUploadBytes(200 * 1024 * 1024);
        // #endregion test-and-deploy/workers/files-5
    }
}
