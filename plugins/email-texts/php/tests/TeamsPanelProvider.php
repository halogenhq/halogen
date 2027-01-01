<?php

declare(strict_types=1);

namespace Halogen\EmailTexts\Tests;

use Halogen\EmailTexts\EmailTexts;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

/** Each team words the emails for itself. */
final class TeamsPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('teams')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->tenant(Team::class)
            ->resources([OrderShippedTextResource::class])
            ->plugins([EmailTexts::make()->tenantTexts()->navigationGroup('Website')]);
    }
}
