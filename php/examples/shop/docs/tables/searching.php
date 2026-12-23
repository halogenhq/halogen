<?php

declare(strict_types=1);

use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$order = new Columns(Order::class);

// #region tables/search/2
$phrases = Table::make([
    TextColumn::make($order->notes)->searchable(),
])->withoutSplitSearchTerms();
// #endregion tables/search/2

// #region tables/searching/extra-fields
$extraFields = Table::make([
    TextColumn::make($order->number)->searchable(),
])->searchable([$order->id, $order->shipping_country]);
// #endregion tables/searching/extra-fields

// #region tables/search/7
$byCustomer = Table::make([
    TextColumn::make($order->number)->searchable(),
])->searchable([$order->id, $order->customer->email]);
// #endregion tables/search/7

return [
    'tables/search/1' => Table::make([
        // #region tables/search/1
        TextColumn::make($order->number)->searchable(),
        TextColumn::relationship($order->customer->name)->label('Customer')->searchable(),
        TextColumn::make($order->total)->money('USD'),
        // #endregion tables/search/1
    ]),
    'tables/search/2' => $phrases,
    'tables/searching/extra-fields' => $extraFields,
    'tables/search/7' => $byCustomer,
];
