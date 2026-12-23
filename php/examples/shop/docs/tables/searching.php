<?php

declare(strict_types=1);

use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$order = new Columns(Order::class);

return [
    'tables/search/1' => Table::make([
        // #region tables/search/1
        TextColumn::make($order->number)->searchable(),
        TextColumn::relationship($order->customer->name)->label('Customer')->searchable(),
        TextColumn::make($order->total)->money('USD'),
        // #endregion tables/search/1
    ]),
];
