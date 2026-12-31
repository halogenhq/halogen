<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Api\Api;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Resource;
use Halogen\ResourceAdditions;
use Halogen\Tests\Fixtures\Plugins\Redirects;

/** A panel that programs alone work in. */
final class FeedPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('feed')->accessFor('open-admin')->withoutUi()->accessTokens()->api(Api::make())->mcp(Mcp::make())->readinessRoute()
            ->plugins([new Redirects('links', also: fn (Panel $panel) => $panel->resources([FeedReaderResource::class]))])
            ->resources([FeedPostResource::class, FeedPaperResource::class, FeedBinderResource::class, FeedUserResource::class, FeedCommentResource::class])
            ->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions) => $additions->openToAi());
    }
}
