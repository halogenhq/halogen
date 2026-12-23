<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\Publication;

final class DepotPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('depot')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)->exportsRetention(2)
            ->resources([OrderResource::class, DepotIssueResource::class, PackerResource::class])->pages([StockDashboard::class])->databaseNotifications()->activityLog()->activityLogPageFor('open-admin');
    }
}
