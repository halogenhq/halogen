<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Providers;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\BookingResource;
use Halogen\Tests\Fixtures\Admin\MeetupResource;
use Halogen\Tests\Fixtures\Admin\MemberResource;
use Halogen\Tests\Fixtures\Admin\PlaceResource;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

final class CommunityPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('community')->renderer(PlainRenderer::class)->accessFor('open-admin')->resources([MemberResource::class, MeetupResource::class, PlaceResource::class, BookingResource::class]);
    }
}
