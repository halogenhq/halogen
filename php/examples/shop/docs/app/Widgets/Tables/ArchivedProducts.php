<?php

declare(strict_types=1);

namespace Docs\Widgets\Tables;

use App\Admin\ProductResource;
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\WidgetTable;

/** @extends TableWidget<Product> */
final class ArchivedProducts extends TableWidget
{
    protected string $resource = ProductResource::class;

    // #region widgets/dashboards/table-filter
    public function content(Context $context, WidgetTable $table, Columns $product): WidgetTable
    {
        return $table->filter($product->status, ProductStatus::Archived);
    }
    // #endregion widgets/dashboards/table-filter
}
