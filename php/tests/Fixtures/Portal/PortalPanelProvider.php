<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Portal;

use Halogen\Accounts\MultiFactorAuthentication;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Vault\Riddle;
use Illuminate\Routing\Router;

final class PortalPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('portal')->renderer(PlainRenderer::class)->accessFor('open-portal')->guard('customers')->withoutLogin()
            ->emailVerification()->profile(ProfilePage::class)->accountDeletion()
            ->multiFactorAuthentication(MultiFactorAuthentication::make()->provider(Riddle::class))
            ->authenticatedRoutes(fn (Router $router) => $router->match(['GET', 'POST'], 'orders', fn (): string => 'Orders')->name('orders'));
    }
}
