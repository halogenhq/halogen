<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Assistant\Assistant;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Resource;
use Halogen\ResourceAdditions;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\StaffResource;

/** The wire's resources with an assistant. */
final class AidePanelProvider extends PanelProvider
{
    public static ?Assistant $assistant = null;

    public function panel(): Panel
    {
        return Panel::make('aide')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)
            ->activityLog()
            ->assistant(self::$assistant ?? Assistant::make())->screens()
            ->resources([AideArticleResource::class, WiredIssueResource::class, WiredSeriesResource::class, WiredTagResource::class, StaffResource::class])
            ->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions) => $additions->openToAi());
    }
}
