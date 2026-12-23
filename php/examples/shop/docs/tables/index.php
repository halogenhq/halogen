<?php

declare(strict_types=1);

use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$product = new Columns(Product::class);

// #region tables/index/stock
$catalog = [
    TextColumn::make($product->name),
    TextColumn::make($product->price)->money('USD'),
];

$stock = Table::make([...$catalog, TextColumn::make($product->stock)->numeric(0)]);
// #endregion tables/index/stock

return ['tables/index/stock' => $stock];
