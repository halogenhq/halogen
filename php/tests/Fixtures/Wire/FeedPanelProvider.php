<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Api\Api;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelProvider;

/** A panel that programs alone work in. */
final class FeedPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('feed')->accessFor('open-admin')->withoutUi()->accessTokens()->api(Api::make())->mcp(Mcp::make())
            ->resources([FeedPostResource::class, FeedPaperResource::class, FeedUserResource::class, FeedCommentResource::class]);
    }
}
