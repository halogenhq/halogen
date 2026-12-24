<?php

declare(strict_types=1);

namespace Tests\Samples;

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use Tests\ServesPanel;

/** Shop's lists, with saved views. */
final class KeptLists
{
    public static function serve(): void
    {
        ServesPanel::serve(ServesPanel::panel()->savedViews()->resources([OrderResource::class, CustomerResource::class, OrderItemResource::class, ProductResource::class, CategoryResource::class, TagResource::class]));
    }
}
