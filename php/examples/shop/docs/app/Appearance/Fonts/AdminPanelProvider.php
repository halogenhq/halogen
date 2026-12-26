<?php

declare(strict_types=1);

namespace Docs\Appearance\Fonts;

use Halogen\Font;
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
            // #region panels/branding/2
            ->font(Font::make('Lexend')->url('/fonts/lexend.css'))
            ->monoFont(Font::make('IBM Plex Mono')->url('/fonts/ibm-plex-mono.css'));
        // #endregion panels/branding/2
    }
}
