<?php

declare(strict_types=1);

namespace App\Providers;

use App\Models\Category;
use App\Models\Product;
use App\Policies\AdminPolicy;
use Illuminate\Database\Eloquent\Relations\Relation;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Gate::define('view-panel', [AdminPolicy::class, 'viewPanel']);

        // What a polymorphic column of the shop stores for each model.
        Relation::morphMap(['product' => Product::class, 'category' => Category::class]);
    }
}
