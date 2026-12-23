<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

final class ReadingPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('reading')->renderer(PlainRenderer::class)->accessFor('open-admin')
            ->resources([ReadingPaperResource::class, BinderResource::class]);
    }
}
