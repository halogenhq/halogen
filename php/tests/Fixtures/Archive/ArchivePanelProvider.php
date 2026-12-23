<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

final class ArchivePanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('archive')->renderer(PlainRenderer::class)->accessFor('open-admin')->filesDisk('local')
            ->resources([PaperResource::class, BinderResource::class]);
    }
}
