<?php

declare(strict_types=1);

use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Table\Collation;
use Halogen\Table\Nulls;
use Halogen\Table\Sort;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Facades\DB;

$category = new Columns(Category::class);
$order = new Columns(Order::class);
$product = new Columns(Product::class);
$customer = new Columns(Customer::class);

// #region tables/search/sort-1
$sortable = Table::make([
    TextColumn::make($order->number),
    TextColumn::relationship($order->customer->name)->label('Customer')->sortable(),
    TextColumn::make($order->total)->money('USD')->sortable(),
]);
// #endregion tables/search/sort-1

// #region tables/sorting-and-pagination/default-sort
$latestFirst = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->placed_at)->dateTime()->sortable(),
])->defaultSort($order->placed_at, SortDirection::Descending);
// #endregion tables/sorting-and-pagination/default-sort

// #region tables/search/sort-2
$byCountry = Table::make([
    TextColumn::make($customer->country),
    TextColumn::make($customer->name),
])->defaultSortBy([Sort::ascending($customer->country), Sort::ascending($customer->name)]);
// #endregion tables/search/sort-2

// #region tables/search/pagination-1
$pageSizes = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->paginated([25, 50, 100])->defaultPaginationPageOption(50);
// #endregion tables/search/pagination-1

// #region tables/search/pagination-3
$uncounted = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->simplePaginate();
// #endregion tables/search/pagination-3

// #region tables/search/pagination-4
$byCursor = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->placed_at)->dateTime(),
])->cursorPaginate()->defaultSort($order->placed_at, SortDirection::Descending);
// #endregion tables/search/pagination-4

// #region tables/sorting-and-pagination/selection-limit
$fewSelectable = Table::make([
    TextColumn::make($order->number),
])->maxSelectableRecords(200);
// #endregion tables/sorting-and-pagination/selection-limit

// #region tables/sorting-and-pagination/current-page-only
$onePageSelectable = Table::make([
    TextColumn::make($order->number),
])->selectCurrentPageOnly();
// #endregion tables/sorting-and-pagination/current-page-only

// #region tables/search/sort-3
$waitingFirst = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->shipped_at)->dateTime(),
])->defaultSortBy([
    Sort::using('waiting_first', fn (Builder $query, SortDirection $direction) => $query
        ->orderBy(DB::raw('shipped_at is null'), $direction)
        ->orderBy('placed_at', $direction), SortDirection::Descending),
]);
// #endregion tables/search/sort-3

// #region tables/sorting-and-pagination/all-records
$withAll = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->paginated([25, 50])->allPaginationPageOption();
// #endregion tables/sorting-and-pagination/all-records

// #region tables/search/pagination-6
$onOnePage = Table::make([
    TextColumn::make($category->name),
])->withoutPagination();
// #endregion tables/search/pagination-6

// #region tables/sorting-and-pagination/extreme-links
$withEnds = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->extremePaginationLinks();
// #endregion tables/sorting-and-pagination/extreme-links

// #region tables/search/pagination-2
$countedInPart = Table::make([
    TextColumn::make($customer->name),
])->countLimit(10_000);
// #endregion tables/search/pagination-2

// #region tables/search/pagination-5
$scrolled = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->placed_at)->dateTime(),
])->infiniteScroll()->defaultSort($order->placed_at, SortDirection::Descending);
// #endregion tables/search/pagination-5

// #region tables/sorting-and-pagination/lazy-loaded
$lazy = Table::make([
    TextColumn::make($order->number),
])->lazyLoaded();
// #endregion tables/sorting-and-pagination/lazy-loaded

return [
    'tables/search/sort-1' => $sortable,
    'tables/sorting-and-pagination/default-sort' => $latestFirst,
    'tables/search/sort-2' => $byCountry,
    'tables/search/pagination-1' => $pageSizes,
    'tables/search/pagination-3' => $uncounted,
    'tables/search/pagination-4' => $byCursor,
    'tables/sorting-and-pagination/selection-limit' => $fewSelectable,
    'tables/sorting-and-pagination/current-page-only' => $onePageSelectable,
    'tables/search/sort-3' => $waitingFirst,
    'tables/sorting-and-pagination/all-records' => $withAll,
    'tables/search/pagination-6' => $onOnePage,
    'tables/sorting-and-pagination/extreme-links' => $withEnds,
    'tables/search/pagination-2' => $countedInPart,
    'tables/search/pagination-5' => $scrolled,
    'tables/sorting-and-pagination/lazy-loaded' => $lazy,
    'tables/search/sort-4' => Table::make([
        TextColumn::make($order->number),
        // #region tables/search/sort-4
        TextColumn::make($order->shipped_at)->dateTime()->sortable()->sortNulls(Nulls::First),
        // #endregion tables/search/sort-4
    ]),
    'tables/search/sort-5' => Table::make([
        // #region tables/search/sort-5
        TextColumn::make($product->sku)->sortable()->sortCollation(Collation::Binary),
        // #endregion tables/search/sort-5
    ]),
];
