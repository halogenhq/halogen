<?php

declare(strict_types=1);

use App\Models\Product;
use Carbon\CarbonImmutable;
use Halogen\Eloquent\Columns;
use Halogen\Schema\PlannerView;
use Halogen\Table\Planner;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$product = new Columns(Product::class);

// #region tables/planner/options-limit
$everyCategory = Table::make([
    TextColumn::make($product->name),
])->planner(
    Planner::make($product->sale_starts_at)
        ->end($product->sale_ends_at)
        ->relationship($product->category->name)
        ->optionsLimit(100),
);
// #endregion tables/planner/options-limit

// #region tables/planner/default-view
$month = Table::make([
    TextColumn::make($product->name),
])->planner(
    Planner::make($product->sale_starts_at)
        ->end($product->sale_ends_at)
        ->relationship($product->category->name)
        ->defaultView(PlannerView::Month),
);
// #endregion tables/planner/default-view

// #region tables/planner/hours
$openingHours = Table::make([
    TextColumn::make($product->name),
])->planner(
    Planner::make($product->sale_starts_at)
        ->end($product->sale_ends_at)
        ->relationship($product->category->name)
        ->hours('08:00', '18:00'),
);
// #endregion tables/planner/hours

// #region tables/planner/unavailable
// The week after each sale, when its category has no other.
$restAfterSales = fn (array $categories, CarbonImmutable $from, CarbonImmutable $until): array => Product::query()
    ->whereIn('category_id', $categories)
    ->where('sale_ends_at', '>', $from->subWeek())
    ->where('sale_ends_at', '<', $until)
    ->get()
    ->map(function (Product $product): array {
        $ended = CarbonImmutable::parse($product->sale_ends_at);

        return [$product->category_id, $ended, $ended->addWeek()];
    })
    ->all();

$withRest = Table::make([
    TextColumn::make($product->name),
])->planner(
    Planner::make($product->sale_starts_at)
        ->end($product->sale_ends_at)
        ->relationship($product->category->name)
        ->defaultView(PlannerView::Month)
        ->unavailableUsing($restAfterSales),
);
// #endregion tables/planner/unavailable

// #region tables/planner/without-moves
$fixed = Table::make([
    TextColumn::make($product->name),
])->planner(
    Planner::make($product->sale_starts_at)
        ->end($product->sale_ends_at)
        ->relationship($product->category->name)
        ->withoutMoves(),
);
// #endregion tables/planner/without-moves

return [
    'tables/planner/options-limit' => $everyCategory,
    'tables/planner/default-view' => $month,
    'tables/planner/hours' => $openingHours,
    'tables/planner/unavailable' => $withRest,
    'tables/planner/without-moves' => $fixed,
];
