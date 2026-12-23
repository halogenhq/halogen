<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Admin\UserResource;

final class DeskPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('desk')->renderer(PlainRenderer::class)->accessFor('open-admin')->databaseNotifications()->resources([StoryResource::class, DossierResource::class, ArchiveResource::class, FeedResource::class, UserResource::class]);
    }
}
