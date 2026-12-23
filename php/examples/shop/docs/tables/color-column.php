<?php

declare(strict_types=1);

use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Table\ColorColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$product = new Columns(Product::class);

return [
    'tables/color-column/swatches' => Table::make([
        TextColumn::make($product->name),
        // #region tables/color-column/swatches
        ColorColumn::make($product->colors),
        // #endregion tables/color-column/swatches
    ]),
    'tables/icon-column/color-column-1' => Table::make([
        // #region tables/icon-column/color-column-1
        ColorColumn::make($product->colors)->label('Comes in')->copyable()->wrap(),
        // #endregion tables/icon-column/color-column-1
    ]),
];
