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
        // #region panels/configuration/2
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->resourceCreatePageRedirect(RedirectPage::Index)
            ->resourceEditPageRedirect(RedirectPage::Index);
        // #endregion panels/configuration/2
    }

    public static function files(): Panel
    {
        // #region panels/configuration/3
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->maxPendingUploadBytes(64 * 1024 * 1024)
            ->filesDisk('local')
            ->exportsRetention(days: 2);
        // #endregion panels/configuration/3
    }
}
