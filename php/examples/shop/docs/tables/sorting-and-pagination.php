<?php

declare(strict_types=1);

use App\Models\Customer;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Table\Sort;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$order = new Columns(Order::class);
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

return [
    'tables/search/sort-1' => $sortable,
    'tables/sorting-and-pagination/default-sort' => $latestFirst,
    'tables/search/sort-2' => $byCountry,
    'tables/search/pagination-1' => $pageSizes,
    'tables/search/pagination-3' => $uncounted,
    'tables/search/pagination-4' => $byCursor,
    'tables/sorting-and-pagination/selection-limit' => $fewSelectable,
    'tables/sorting-and-pagination/current-page-only' => $onePageSelectable,
];
