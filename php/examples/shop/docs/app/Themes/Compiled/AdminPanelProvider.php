<?php

declare(strict_types=1);

namespace Docs\Themes\Compiled;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region extending/themes/4
            ->theme('/build/halogen/theme.css');
        // #endregion extending/themes/4
    }
}
