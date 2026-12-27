<?php

declare(strict_types=1);

namespace Halogen\Maps\Tests;

use Halogen\Maps\Maps;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class TextPlacePanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('text')->path('text')->renderer(React::class)->accessFor('open-admin')->resources([TextPlaceResource::class])->plugins([Maps::make()]);
    }
}
