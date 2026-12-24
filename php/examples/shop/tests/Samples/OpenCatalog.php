<?php

declare(strict_types=1);

namespace Tests\Samples;

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Models\Product;
use Docs\Authorization\Guests\AdminPanelProvider;
use Docs\Authorization\Guests\ProductPolicy;
use Illuminate\Support\Facades\Gate;
use Tests\ServesPanel;

/** The catalog that guests read, beside the orders that they don't. */
final class OpenCatalog
{
    public static function serve(): void
    {
        Gate::policy(Product::class, ProductPolicy::class);
        ServesPanel::serve((new AdminPanelProvider(app()))->panel()->resources([OrderResource::class, OrderItemResource::class, CustomerResource::class, CategoryResource::class]));
    }
}
