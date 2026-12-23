<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Ai\IdentityProvider;
use Halogen\Ai\OAuthServer;
use Halogen\Api\Api;
use Halogen\Mcp\Mcp;
use Halogen\Navigation\MenuItem;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Dashboards\ClearReports;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\StaffResource;
use Halogen\Tests\Fixtures\Newsroom\TagResource;

/** A panel whose publications' records programs read and write. */
final class WirePanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('wire')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)
            ->profile(WiredProfile::class)
            ->accessTokens()
            ->oauth(OAuthServer::make()->dynamicClientRegistration()->identityProvider(IdentityProvider::make('https://idp.example', 'https://idp.example/keys')->tenant('acme')))
            ->maxTokenLifetime(90)
            ->api(Api::make()->rateLimit(20)->writeRateLimit(6)->action(ClearReports::class))
            ->mcp(Mcp::make()->rateLimit(20)->writeRateLimit(6)->allowedOrigins('https://claude.ai:443')->action(ClearReports::class))
            ->userMenuItems([MenuItem::action(ClearReports::class)])
            ->resources([WiredArticleResource::class, WiredIssueResource::class, WiredSeriesResource::class, TagResource::class, StaffResource::class]);
    }
}
