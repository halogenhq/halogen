<?php

declare(strict_types=1);

namespace Docs\Appearance\Palette;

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
            // #region panels/branding/colors-1
            ->colors(
                Colors::make()
                    ->primary('#3654d5')
                    ->success('oklch(0.58 0.15 150)'),
            );
        // #endregion panels/branding/colors-1
    }
}
