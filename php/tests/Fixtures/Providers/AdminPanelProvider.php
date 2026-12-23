<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Providers;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Admin\PostResource;
use Halogen\Tests\Fixtures\Admin\UserResource;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')->brandName('The Forge')->renderer(PlainRenderer::class)->accessFor('open-admin')
            ->resources([PostResource::class, UserResource::class]);
    }
}
