<?php

declare(strict_types=1);

namespace Halogen\Maps\Tests;

use Halogen\Maps\Maps;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class OwnTilesPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('own')
            ->path('own')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->resources([VenueResource::class])
            ->plugins([Maps::make()->tiles('https://tiles.example.com:8443/{z}/{x}/{y}{r}.png?key=1', '© Example')->link('https://maps.example.com/?q={lat},{lng}')]);
    }
}
