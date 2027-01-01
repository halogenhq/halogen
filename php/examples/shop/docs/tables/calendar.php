<?php

declare(strict_types=1);

use App\Models\Order;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Schema\CalendarView;
use Halogen\Schema\Color;
use Halogen\Table\Calendar;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Support\Str;

$order = new Columns(Order::class);
$product = new Columns(Product::class);

// #region tables/calendar/end
$sales = Table::make([
    TextColumn::make($product->name),
])->calendar(Calendar::make($product->sale_starts_at)->end($product->sale_ends_at));
// #endregion tables/calendar/end

// #region tables/calendar/title
$byCode = Table::make([
    TextColumn::make($product->name),
])->calendar(Calendar::make($product->sale_starts_at)->end($product->sale_ends_at)->title($product->sku));
// #endregion tables/calendar/title

// #region tables/calendar/color
$green = Table::make([
    TextColumn::make($product->name),
])->calendar(Calendar::make($product->sale_starts_at)->end($product->sale_ends_at)->color(Color::Success));
// #endregion tables/calendar/color

// #region tables/calendar/color-with
$byKind = Table::make([
    TextColumn::make($product->name),
])->calendar(
    Calendar::make($product->sale_starts_at)
        ->end($product->sale_ends_at)
        ->title($product->sku)
        ->colorUsing(fn (Product $product): ?Color => match (Str::before($product->sku, '-')) {
            'AUD' => Color::Info,
            'BAG' => Color::Success,
            default => null,
        }),
);
// #endregion tables/calendar/color-with

// #region tables/calendar/default-view
$week = Table::make([
    TextColumn::make($order->number),
])->calendar(Calendar::make($order->placed_at)->defaultView(CalendarView::Week));
// #endregion tables/calendar/default-view

// #region tables/calendar/without-moves
$fixed = Table::make([
    TextColumn::make($order->number),
])->calendar(Calendar::make($order->placed_at)->withoutMoves());
// #endregion tables/calendar/without-moves

return [
    'tables/calendar/end' => $sales,
    'tables/calendar/title' => $byCode,
    'tables/calendar/color' => $green,
    'tables/calendar/color-with' => $byKind,
    'tables/calendar/default-view' => $week,
    'tables/calendar/without-moves' => $fixed,
];
