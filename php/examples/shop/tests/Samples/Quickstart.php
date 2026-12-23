<?php

declare(strict_types=1);

namespace Tests\Samples;

use App\Admin\ProductResource;
use App\Models\Product;
use Docs\Quickstart\ProductPolicy;
use Docs\Quickstart\ProductResource as QuickstartResource;
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Schema;
use Illuminate\Support\Str;
use LogicException;
use PHPUnit\Framework\Assert;

/** The quickstart's application, whose products take the place of Shop's. */
final class Quickstart
{
    public static function start(): void
    {
        // The items of the seeded orders keep their keys until the test rolls back.
        if (DB::getDriverName() === 'pgsql') {
            DB::statement('drop table products cascade');
        } elseif (DB::getDriverName() !== 'sqlite') {
            Assert::markTestSkipped('MySQL and MariaDB keep a dropped table dropped after the test.');
        } else {
            DB::statement('PRAGMA defer_foreign_keys = ON');
            Schema::drop('products');
        }
        $migration = require dirname(__DIR__, 2).'/docs/database/quickstart/create_products_table.php';
        if (! $migration instanceof Migration || ! method_exists($migration, 'up')) {
            throw new LogicException('The page has no migration.');
        }
        $migration->up();
        // Shop's model finds a product by its slug.
        Schema::table('products', fn (Blueprint $table) => $table->string('slug')->nullable());
        Product::creating(fn (Product $product) => $product->forceFill(['slug' => Str::slug($product->name)]));
        app()->bind(ProductResource::class, QuickstartResource::class);
        Gate::policy(Product::class, ProductPolicy::class);
    }
}
