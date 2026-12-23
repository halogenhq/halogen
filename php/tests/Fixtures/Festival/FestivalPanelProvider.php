<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

final class FestivalPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('festival')->renderer(PlainRenderer::class)->accessFor('open-admin')->filesDisk('local')->activityLog()
            ->resources([FestivalResource::class, SlotResource::class, CueResource::class, BandResource::class, GigResource::class, HallResource::class, RiderResource::class]);
    }
}
