<?php

declare(strict_types=1);

namespace Docs\Appearance\Teal;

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
            // #region panels/branding/colors-4
            ->colors(Colors::make()->primary('#3654d5')->register('teal', '#0d9488'));
        // #endregion panels/branding/colors-4
    }
}
