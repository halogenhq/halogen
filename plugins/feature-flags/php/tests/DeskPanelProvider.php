<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags\Tests;

use Halogen\Eloquent\Columns;
use Halogen\FeatureFlags\FeatureFlags;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

/** A panel for each team. */
final class DeskPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('desk')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->tenant(Team::class)
            ->resources([TeammateResource::class])
            ->plugins([FeatureFlags::make()->featureScope((new Columns(Member::class))->email)]);
    }
}
