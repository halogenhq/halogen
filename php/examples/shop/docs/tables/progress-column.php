<?php

declare(strict_types=1);

use App\Models\Customer;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Color;
use Halogen\Table\ProgressColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$product = new Columns(Product::class);
$customer = new Columns(Customer::class);

return [
    'tables/icon-column/progress-column-1' => Table::make([
        // #region tables/icon-column/progress-column-1
        ProgressColumn::make($product->stock)->maxValue(100)->sortable(),
        // #endregion tables/icon-column/progress-column-1
    ]),
    'tables/icon-column/progress-column-3' => Table::make([
        // #region tables/icon-column/progress-column-3
        ProgressColumn::make($product->sale_price)->max($product->price)->placeholder('Not on sale'),
        // #endregion tables/icon-column/progress-column-3
    ]),
    'tables/icon-column/progress-column-4' => Table::make([
        // #region tables/icon-column/progress-column-4
        ProgressColumn::make($product->stock)
            ->maxUsing(fn (Product $product): ?int => $product->stock_levels[1] ?? null),
        // #endregion tables/icon-column/progress-column-4
    ]),
    'tables/icon-column/progress-column-5' => Table::make([
        // #region tables/icon-column/progress-column-5
        ProgressColumn::make($product->stock)
            ->maxValue(100)
            ->color(Color::Danger)
            ->thresholds([20 => Color::Warning, 50 => Color::Success]),
        // #endregion tables/icon-column/progress-column-5
    ]),
    'tables/icon-column/progress-column-6' => Table::make([
        // #region tables/icon-column/progress-column-6
        ProgressColumn::make($product->cost)
            ->max($product->price)
            ->placeholder('No cost yet')
            ->lowerIsBetter(),
        // #endregion tables/icon-column/progress-column-6
    ]),
    'tables/icon-column/progress-column-7' => Table::make([
        // #region tables/icon-column/progress-column-7
        ProgressColumn::make($product->stock)
            ->maxValue(100)
            ->descriptionUsing(fn (Product $product): ?string => $product->stock < 30 ? 'Running low' : null),
        // #endregion tables/icon-column/progress-column-7
    ]),
    'tables/progress-column/tooltip' => Table::make([
        // #region tables/progress-column/tooltip
        ProgressColumn::make($product->stock)
            ->maxValue(100)
            ->tooltipUsing(fn (Product $product): string => "{$product->stock} units in stock"),
        // #endregion tables/progress-column/tooltip
    ]),
    'tables/icon-column/progress-column-8' => Table::make([
        TextColumn::make($customer->name),
        // #region tables/icon-column/progress-column-8
        ProgressColumn::count($customer->orders)->label('Loyalty')->maxValue(10),
        // #endregion tables/icon-column/progress-column-8
    ]),
    'tables/icon-column/progress-column-9' => Table::make([
        TextColumn::make($customer->name),
        // #region tables/icon-column/progress-column-9
        ProgressColumn::sum($customer->orders->total)->label('Spent')->maxValue(1_000),
        // #endregion tables/icon-column/progress-column-9
    ]),
];
