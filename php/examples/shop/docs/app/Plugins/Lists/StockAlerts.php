<?php

declare(strict_types=1);

namespace Docs\Plugins\Lists;

// #region extending/build-a-plugin/resources-with
use App\Models\Product;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Resource;
use Halogen\ResourceAdditions;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Collection;

final class StockAlerts implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'stock-alerts';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->resourcesUsing(function (Resource $resource, ResourceAdditions $additions): void {
            if ($resource->slug() === 'products') {
                $additions->addColumns([
                    TextColumn::loaded('sold_out', self::soldOut(...))->label('Sold out'),
                ]);
            }
        });
    }

    /**
     * A mark for each listed product without a unit in stock.
     *
     * @param  Collection<int, Product>  $products
     * @return array<string>
     */
    private static function soldOut(Collection $products): array
    {
        return Product::query()
            ->whereKey($products->modelKeys())
            ->where('stock', 0)
            ->get()
            ->mapWithKeys(fn (Product $product): array => [$product->id => 'Sold out'])
            ->all();
    }
}
// #endregion extending/build-a-plugin/resources-with
