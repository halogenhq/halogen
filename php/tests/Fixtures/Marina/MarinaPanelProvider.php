<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Marina;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

final class MarinaPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('marina')->renderer(PlainRenderer::class)->accessFor('open-marina')->withoutTopbar()->databaseNotifications()->resources([PierResource::class, BoatResource::class]);
    }
}
