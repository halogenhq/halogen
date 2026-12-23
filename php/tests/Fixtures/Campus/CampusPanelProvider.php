<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Campus;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\Publication;

final class CampusPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('campus')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)->filesDisk('local')
            ->resources([CampusCourses::class, CampusLessons::class])->databaseNotifications()->broadcasting();
    }
}
