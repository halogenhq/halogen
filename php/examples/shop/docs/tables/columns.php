<?php

declare(strict_types=1);

use App\Models\Customer;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$customer = new Columns(Customer::class);
$order = new Columns(Order::class);

return [
    'tables/column-basics/5' => Table::make([
        // #region tables/column-basics/5
        TextColumn::make($order->placed_at)->dateTime()->sortable(),
        // #endregion tables/column-basics/5
    ]),
    'tables/column-basics/6' => Table::make([
        // #region tables/column-basics/6
        TextColumn::make($customer->email)->searchable(),
        // #endregion tables/column-basics/6
    ]),
    'tables/column-basics/7' => Table::make([
        // #region tables/column-basics/7
        TextColumn::make($customer->created_at)->date()->toggleable(),
        // #endregion tables/column-basics/7
    ]),
    'tables/column-basics/8' => Table::make([
        TextColumn::make($customer->name),
        // #region tables/column-basics/8
        TextColumn::make($customer->phone)->toggleableHiddenByDefault(),
        // #endregion tables/column-basics/8
    ]),
];
