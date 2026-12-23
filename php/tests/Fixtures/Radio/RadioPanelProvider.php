<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Radio;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\Publication;

final class RadioPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('radio')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)
            ->resources([ParcelResource::class])->pages([RadioDashboard::class])->databaseNotifications()->broadcasting();
    }
}
