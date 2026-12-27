<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Dashboards;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Admin\UserResource;
use Halogen\Tests\Fixtures\Desk\StoryResource;

final class DashboardPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->databaseNotifications()->dashboardLayouts()
            ->resources([StoryResource::class, UserResource::class])
            ->pages([NewsroomDashboard::class, DeskDashboard::class, ReportsDashboard::class])
            ->widgets([Visitors::class, Uptime::class]);
    }
}
