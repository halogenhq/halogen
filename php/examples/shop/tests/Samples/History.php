<?php

declare(strict_types=1);

namespace Tests\Samples;

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use Halogen\Panel;
use Tests\ServesPanel;

/** Shop's panel with the activity log. */
final class History
{
    public static function serve(?Panel $panel = null): void
    {
        ServesPanel::serve(($panel ?? ServesPanel::panel()->activityLog())->resources([
            OrderResource::class, OrderItemResource::class, CustomerResource::class, ProductResource::class, CategoryResource::class, TagResource::class,
        ]));
    }
}
