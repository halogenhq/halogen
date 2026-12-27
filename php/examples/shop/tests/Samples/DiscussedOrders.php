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
use Halogen\Assistant\Assistant;
use Halogen\Panel;
use Tests\ServesPanel;

/** The orders of the page on collaboration. */
final class DiscussedOrders
{
    public static function serve(): void
    {
        self::with(Collaboration\Snippets::discussions(), Collaboration\OrderResource::class);
    }

    public static function serveWithAssistant(): void
    {
        self::with(Collaboration\Snippets::discussions()->assistant(Assistant::make()), Collaboration\Assistant\OrderResource::class);
    }

    /** @param class-string<OrderResource> $orders */
    private static function with(Panel $panel, string $orders): void
    {
        app()->bind(OrderResource::class, $orders);
        ServesPanel::serve($panel->resources([
            OrderResource::class,
            CustomerResource::class,
            ProductResource::class,
            CategoryResource::class,
            OrderItemResource::class,
            TagResource::class,
        ]));
    }
}
