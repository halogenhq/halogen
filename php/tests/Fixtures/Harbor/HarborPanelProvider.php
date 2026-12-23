<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Harbor;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

final class HarborPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('harbor')->renderer(PlainRenderer::class)->accessFor('open-harbor')->withoutTopbar()->databaseNotifications()->resources([PierResource::class, BoatResource::class]);
    }
}
