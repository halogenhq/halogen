<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Gazette;

use Halogen\Api\Api;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\StaffResource;
use Halogen\Tests\Fixtures\Wire\WiredProfile;

/** A panel whose articles hold values in a table of their own. */
final class GazettePanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('gazette')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)
            ->profile(WiredProfile::class)->accessTokens()->activityLog()->databaseNotifications()->api(Api::make())->mcp(Mcp::make())
            ->resources([GazetteArticleResource::class, GazetteIssueResource::class, StaffResource::class]);
    }
}
