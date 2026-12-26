<?php

declare(strict_types=1);

use App\Models\Product;
use Docs\Tables\ColorColumn\ProductResource;
use Halogen\Eloquent\Columns;
use Halogen\Table\ColorColumn;
use Halogen\Table\Table;

$product = new Columns(Product::class);

return [
    'tables/color-column/swatches' => (new ProductResource)->table($product),
    'tables/icon-column/color-column-1' => Table::make([
        // #region tables/icon-column/color-column-1
        ColorColumn::make($product->colors)->label('Comes in')->copyable()->wrap(),
        // #endregion tables/icon-column/color-column-1
    ]),
];
