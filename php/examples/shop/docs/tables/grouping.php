<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Models\Order;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Table\Group;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$order = new Columns(Order::class);
$product = new Columns(Product::class);

// #region tables/grouping/1
$choices = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->groups([Group::make($order->status), Group::make($order->shipping_country)]);
// #endregion tables/grouping/1

// #region tables/grouping/default
$byCountry = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->groups([Group::make($order->shipping_country)])->defaultGroup($order->shipping_country);
// #endregion tables/grouping/default

// #region tables/grouping/label
$byDestination = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->groups([Group::make($order->shipping_country)->label('Destination')]);
// #endregion tables/grouping/label

// #region tables/grouping/labels
$byStatus = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->groups([
    Group::make($order->status)->labels([
        OrderStatus::Processing->value => 'Being packed',
        OrderStatus::Pending->value => 'Waiting for payment',
        OrderStatus::Shipped->value => 'With the carrier',
    ]),
]);
// #endregion tables/grouping/labels

// #region tables/grouping/3
$byDay = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->groups([Group::date($order->placed_at)->label('Day placed')->descending()]);
// #endregion tables/grouping/3

// #region tables/grouping/2
$byCategory = Table::make([
    TextColumn::make($product->name),
    TextColumn::make($product->price)->money('USD'),
])->groups([Group::relationship($product->category->name)]);
// #endregion tables/grouping/2

// #region tables/grouping/collapsible
$collapsible = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->groups([Group::make($order->shipping_country)->collapsible()]);
// #endregion tables/grouping/collapsible

// #region tables/grouping/collapsed
$collapsed = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->groups([Group::make($order->shipping_country)->collapsed()])->defaultGroup($order->shipping_country);
// #endregion tables/grouping/collapsed

return [
    'tables/grouping/1' => $choices,
    'tables/grouping/default' => $byCountry,
    'tables/grouping/label' => $byDestination,
    'tables/grouping/labels' => $byStatus,
    'tables/grouping/3' => $byDay,
    'tables/grouping/2' => $byCategory,
    'tables/grouping/collapsible' => $collapsible,
    'tables/grouping/collapsed' => $collapsed,
];
