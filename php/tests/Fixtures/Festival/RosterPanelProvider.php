<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Api\Api;
use Halogen\Assistant\Assistant;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

final class RosterPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('roster')->renderer(PlainRenderer::class)->accessFor('open-admin')->accessTokens()->api(Api::make())->mcp(Mcp::make())->assistant(Assistant::make()->rateLimit(50))
            ->resources([RosterResource::class, SlotResource::class, CueResource::class, GigResource::class, HallResource::class, RiderResource::class, BandResource::class]);
    }
}
