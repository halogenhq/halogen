<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

final class NewsroomPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('newsroom')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)
            ->resources([ArticleResource::class, IssueResource::class, TagResource::class, VenueResource::class, StaffResource::class, SeriesResource::class]);
    }
}
