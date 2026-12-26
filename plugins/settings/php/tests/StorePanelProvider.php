<?php

declare(strict_types=1);

namespace Halogen\Settings\Tests;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class StorePanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('stores')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->tenant(Store::class)
            ->pages([StorePage::class]);
    }
}
