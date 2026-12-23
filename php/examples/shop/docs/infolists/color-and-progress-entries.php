<?php

declare(strict_types=1);

use App\Models\Customer;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Entries\ColorEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\ProgressEntry;
use Halogen\Schema\Color;

$customer = new Columns(Customer::class);
$product = new Columns(Product::class);

return [
    'infolists/icon-entry/color-entry-1' => Infolist::make([
        // #region infolists/icon-entry/color-entry-1
        ColorEntry::make($product->colors),
        // #endregion infolists/icon-entry/color-entry-1
    ]),
    'infolists/color-and-progress-entries/copyable' => Infolist::make([
        // #region infolists/color-and-progress-entries/copyable
        ColorEntry::make($product->colors)->copyable()->wrap(),
        // #endregion infolists/color-and-progress-entries/copyable
    ]),
    'infolists/icon-entry/progress-entry-1' => Infolist::make([
        // #region infolists/icon-entry/progress-entry-1
        ProgressEntry::make($product->stock)->maxValue(100),
        // #endregion infolists/icon-entry/progress-entry-1
    ]),
    'infolists/icon-entry/progress-entry-3' => Infolist::make([
        // #region infolists/icon-entry/progress-entry-3
        ProgressEntry::make($product->cost)->max($product->price)->visibleFor('viewCost'),
        // #endregion infolists/icon-entry/progress-entry-3
    ]),
    'infolists/icon-entry/progress-entry-4' => Infolist::make([
        // #region infolists/icon-entry/progress-entry-4
        ProgressEntry::make($product->stock)
            ->maxUsing(fn (Product $product): ?int => $product->stock_levels[1] ?? null),
        // #endregion infolists/icon-entry/progress-entry-4
    ]),
    'infolists/icon-entry/progress-entry-5' => Infolist::make([
        // #region infolists/icon-entry/progress-entry-5
        ProgressEntry::make($product->stock)
            ->maxValue(100)
            ->color(Color::Danger)
            ->thresholds([20 => Color::Warning, 50 => Color::Success]),
        // #endregion infolists/icon-entry/progress-entry-5
    ]),
    'infolists/color-and-progress-entries/lower-is-better' => Infolist::make([
        // #region infolists/color-and-progress-entries/lower-is-better
        ProgressEntry::make($product->cost)
            ->max($product->price)
            ->lowerIsBetter()
            ->visibleFor('viewCost'),
        // #endregion infolists/color-and-progress-entries/lower-is-better
    ]),
    'infolists/icon-entry/progress-entry-6' => Infolist::make([
        // #region infolists/icon-entry/progress-entry-6
        ProgressEntry::count($customer->orders)->label('Loyalty')->maxValue(10),
        // #endregion infolists/icon-entry/progress-entry-6
    ]),
    'infolists/icon-entry/progress-entry-7' => Infolist::make([
        // #region infolists/icon-entry/progress-entry-7
        ProgressEntry::sum($customer->orders->total)->label('Spent')->maxValue(1_000),
        // #endregion infolists/icon-entry/progress-entry-7
    ]),
];
