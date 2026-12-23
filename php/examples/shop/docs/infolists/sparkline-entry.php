<?php

declare(strict_types=1);

use App\Models\Customer;
use Docs\Tables\DailyViews;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\SparklineEntry;
use Halogen\Schema\Color;
use Halogen\Schema\Interval;

$customer = new Columns(Customer::class);

return [
    'infolists/sparkline-entry/1' => Infolist::make([
        // #region infolists/sparkline-entry/1
        SparklineEntry::trend($customer->orders->placed_at)
            ->per(Interval::Month)
            ->last(12)
            ->label('Orders per month'),
        // #endregion infolists/sparkline-entry/1
    ]),
    'infolists/sparkline-entry/days' => Infolist::make([
        // #region infolists/sparkline-entry/days
        SparklineEntry::trend($customer->orders->placed_at)->label('Orders in the last 30 days'),
        // #endregion infolists/sparkline-entry/days
    ]),
    'infolists/sparkline-entry/sum' => Infolist::make([
        // #region infolists/sparkline-entry/sum
        SparklineEntry::trend($customer->orders->placed_at)
            ->sum($customer->orders->total)
            ->per(Interval::Month)
            ->last(12)
            ->label('Spent per month'),
        // #endregion infolists/sparkline-entry/sum
    ]),
    'infolists/sparkline-entry/color' => Infolist::make([
        // #region infolists/sparkline-entry/color
        SparklineEntry::trend($customer->orders->placed_at)
            ->per(Interval::Month)
            ->last(12)
            ->color(Color::Success)
            ->label('Orders per month'),
        // #endregion infolists/sparkline-entry/color
    ]),
    'infolists/sparkline-entry/loaded' => Infolist::make([
        // #region infolists/sparkline-entry/loaded
        SparklineEntry::loaded('views', DailyViews::of(...))
            ->label('Visits a day')
            ->placeholder('No visits yet'),
        // #endregion infolists/sparkline-entry/loaded
    ]),
];
