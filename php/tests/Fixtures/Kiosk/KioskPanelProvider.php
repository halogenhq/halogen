<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Kiosk;

use Halogen\Api\Api;
use Halogen\Assistant\Assistant;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

final class KioskPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('kiosk')->renderer(PlainRenderer::class)->accessFor('open-admin')->filesDisk('local')
            ->activityLog()->activityLogPageFor('open-admin')->accessTokens()->api(Api::make())->mcp(Mcp::make())->assistant(Assistant::make())
            ->resources([FlyerResource::class]);
    }
}
