<?php

declare(strict_types=1);

use App\Models\Customer;
use App\Models\Product;
use Docs\Tables\DailyViews;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Color;
use Halogen\Schema\Interval;
use Halogen\Table\SparklineColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$customer = new Columns(Customer::class);
$product = new Columns(Product::class);

return [
    'tables/sparkline-column/1' => Table::make([
        // #region tables/sparkline-column/1
        TextColumn::make($customer->name),
        SparklineColumn::trend($customer->orders->placed_at)
            ->per(Interval::Month)
            ->last(12)
            ->label('Orders per month'),
        // #endregion tables/sparkline-column/1
    ]),
    'tables/sparkline-column/weeks' => Table::make([
        TextColumn::make($customer->name),
        // #region tables/sparkline-column/weeks
        SparklineColumn::trend($customer->orders->placed_at)
            ->per(Interval::Week)
            ->last(8)
            ->label('Orders per week'),
        // #endregion tables/sparkline-column/weeks
    ]),
    'tables/sparkline-column/sum' => Table::make([
        TextColumn::make($customer->name),
        // #region tables/sparkline-column/sum
        SparklineColumn::trend($customer->orders->placed_at)
            ->sum($customer->orders->total)
            ->per(Interval::Month)
            ->last(12)
            ->label('Spent per month'),
        // #endregion tables/sparkline-column/sum
    ]),
    'tables/sparkline-column/color' => Table::make([
        TextColumn::make($customer->name),
        // #region tables/sparkline-column/color
        SparklineColumn::trend($customer->orders->placed_at)
            ->color(Color::Success)
            ->per(Interval::Month)
            ->last(12)
            ->label('Orders per month'),
        // #endregion tables/sparkline-column/color
    ]),
    'tables/sparkline-column/loaded' => Table::make([
        TextColumn::make($product->name),
        // #region tables/sparkline-column/loaded
        SparklineColumn::loaded('views', DailyViews::of(...))->placeholder('No visits yet'),
        // #endregion tables/sparkline-column/loaded
    ]),
];
