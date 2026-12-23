<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Workshop;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

final class WorkshopPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('workshop')->renderer(PlainRenderer::class)->accessFor('open-admin')->timezone('Asia/Ho_Chi_Minh')->savedViews()->resources([RepairResource::class, MechanicResource::class])->pages([Overview::class]);
    }
}
