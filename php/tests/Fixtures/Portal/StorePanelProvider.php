<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Portal;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\Publication;

/** A panel of the same customers, with tenants. */
final class StorePanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('store')->renderer(PlainRenderer::class)->accessFor('open-portal')->guard('customers')->withoutLogin()->tenant(Publication::class);
    }
}
