<?php

declare(strict_types=1);

namespace Tests\Samples;

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use Docs\Collaboration;
use Tests\ServesPanel;

/** The orders of the page on collaboration. */
final class DiscussedOrders
{
    public static function serve(): void
    {
        app()->bind(OrderResource::class, Collaboration\OrderResource::class);
        ServesPanel::serve(Collaboration\Snippets::discussions()->resources([
            OrderResource::class,
            CustomerResource::class,
            ProductResource::class,
            CategoryResource::class,
            OrderItemResource::class,
            TagResource::class,
        ]));
    }
}
