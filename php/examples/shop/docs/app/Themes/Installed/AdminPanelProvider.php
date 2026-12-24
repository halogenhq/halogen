<?php

declare(strict_types=1);

namespace Docs\Themes\Installed;

use Acme\SoftTheme\SoftTheme;
use Halogen\Colors;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region extending/themes/2
            ->themePreset(SoftTheme::make())
            ->colors(Colors::make()->primary('#1447e6'));
        // #endregion extending/themes/2
    }
}
