<?php

declare(strict_types=1);

use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$order = new Columns(Order::class);

// #region test-and-deploy/performance/1
$latest = Table::make([
    TextColumn::make($order->number)->searchable(),
    TextColumn::make($order->placed_at)->dateTime()->sortable(),
])
    ->defaultSort($order->placed_at, SortDirection::Descending)
    ->simplePaginate();
// #endregion test-and-deploy/performance/1

// #region test-and-deploy/performance/large-tables-3
$byCursor = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->placed_at)->dateTime(),
])
    ->defaultSort($order->placed_at, SortDirection::Descending)
    ->cursorPaginate();
// #endregion test-and-deploy/performance/large-tables-3

return [
    'test-and-deploy/performance/1' => $latest,
    'test-and-deploy/performance/large-tables-3' => $byCursor,
];
