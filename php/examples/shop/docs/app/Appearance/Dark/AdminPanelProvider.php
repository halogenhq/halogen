<?php

declare(strict_types=1);

namespace Docs\Appearance\Dark;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\ThemeMode;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/branding/3
            ->defaultThemeMode(ThemeMode::Dark);
        // #endregion panels/branding/3
    }
}
