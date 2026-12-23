<?php

declare(strict_types=1);

namespace Docs\Appearance\Dark;

// #region panels/branding/3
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
            ->accessFor('view-panel')
            ->defaultThemeMode(ThemeMode::Dark);
    }
}
// #endregion panels/branding/3
