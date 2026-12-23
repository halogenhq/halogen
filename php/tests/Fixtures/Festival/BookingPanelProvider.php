<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Assistant\Assistant;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

final class BookingPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('booking')->renderer(PlainRenderer::class)->accessFor('open-admin')->assistant(Assistant::make()->rateLimit(50))->activityLog()
            ->resources([BookingResource::class, SlotResource::class, CueResource::class, BandResource::class, GigResource::class, HallResource::class, RiderResource::class]);
    }
}
