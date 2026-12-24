<?php

declare(strict_types=1);

namespace Tests\Samples;

use App\Admin;
use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\OrderItem;
use App\Models\Product;
use App\Models\User;
use Database\Factories\CategoryFactory;
use Database\Factories\CustomerFactory;
use Database\Factories\OrderFactory;
use Database\Factories\OrderItemFactory;
use Database\Factories\UserFactory;
use Docs\Tutorial as Chapters;
use Halogen\PanelProvider;
use Illuminate\Database\Eloquent\Factories\Factory;
use Tests\ServesPanel;

/** The tutorial's application, over the tables of Shop. */
final class Tutorial
{
    /**
     * @param  class-string<PanelProvider>  $panel
     * @param  array<class-string, class-string>  $samples  The chapter's classes, by Shop's.
     */
    public static function start(string $panel = Chapters\OrderPages\AdminPanelProvider::class, array $samples = []): void
    {
        foreach ([
            Admin\CategoryResource::class => Chapters\Catalog\CategoryResource::class,
            Admin\CustomerResource::class => Chapters\Orders\CustomerResource::class,
            Admin\Dashboards\ShopDashboard::class => Chapters\Dashboard\ShopDashboard::class,
            Admin\ProductResource::class => Chapters\Catalog\ProductResource::class,
            Admin\Widgets\ShopOverview::class => Chapters\Dashboard\ShopOverview::class,
            ...$samples,
        ] as $class => $sample) {
            app()->bind($class, $sample);
        }
        // Quickstart's products have neither a category nor a slug.
        $factories = [
            Category::class => CategoryFactory::class,
            Customer::class => CustomerFactory::class,
            Order::class => OrderFactory::class,
            OrderItem::class => OrderItemFactory::class,
            Product::class => Chapters\Catalog\ProductFactory::class,
        ];
        Factory::guessFactoryNamesUsing(fn (string $model): string => $factories[$model] ?? UserFactory::class);
        Factory::guessModelNamesUsing(fn (Factory $factory): string => array_flip($factories)[$factory::class] ?? User::class);
        ServesPanel::serve($panel);
    }
}
