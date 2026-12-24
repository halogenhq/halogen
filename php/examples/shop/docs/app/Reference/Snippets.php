<?php

declare(strict_types=1);

namespace Docs\Reference;

use Halogen\Panel;
use Halogen\React\React;
use Halogen\RedirectPage;

final class Snippets
{
    public static function saving(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/configuration/2
            ->resourceCreatePageRedirect(RedirectPage::Index)
            ->resourceEditPageRedirect(RedirectPage::Index);
        // #endregion panels/configuration/2
    }

    public static function files(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/configuration/3
            ->maxPendingUploadBytes(64 * 1024 * 1024)
            ->filesDisk('local')
            ->exportsRetention(days: 2);
        // #endregion panels/configuration/3
    }
}
