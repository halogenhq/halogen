<?php

declare(strict_types=1);

namespace Docs\CustomPages\Report;

// #region panels/pages/4
use App\Admin\ProductResource;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\WidgetTable;
use Illuminate\Database\Eloquent\Builder;

/** @extends TableWidget<Product> */
final class LowStock extends TableWidget
{
    protected string $resource = ProductResource::class;

    public function heading(Context $context): string
    {
        return 'Products to reorder';
    }

    public function content(Context $context, WidgetTable $table, Columns $product): WidgetTable
    {
        return $table
            ->columns(['name', 'stock'])
            ->queryUsing(fn (Builder $products): Builder => $products->where('stock', '<', 10))
            ->defaultSort($product->stock);
    }
}
// #endregion panels/pages/4
