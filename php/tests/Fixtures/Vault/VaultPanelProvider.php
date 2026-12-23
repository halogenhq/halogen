<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Vault;

use Halogen\Accounts\AppAuthentication;
use Halogen\Accounts\EmailAuthentication;
use Halogen\Accounts\MultiFactorAuthentication;
use Halogen\Ai\OAuthServer;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Wire\FeedPostResource;
use Illuminate\Routing\Router;

final class VaultPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('vault')->renderer(PlainRenderer::class)->activityLog()->accessFor('open-vault')->profile(ProfilePage::class)
            ->multiFactorAuthentication(MultiFactorAuthentication::make()
                ->app(AppAuthentication::make()->recoverable())
                ->email(EmailAuthentication::make())
                ->passkeys()
                ->provider(Riddle::class)
                ->requiredFor('hold-the-key'))
            ->passkeyLogin()->broadcasting()
            ->accessTokens()->oauth(OAuthServer::make()->dynamicClientRegistration())->mcp(Mcp::make())->resources([FeedPostResource::class])
            ->authenticatedRoutes(fn (Router $router) => $router->get('keys.csv', fn (): string => 'key')->name('keys'));
    }
}
