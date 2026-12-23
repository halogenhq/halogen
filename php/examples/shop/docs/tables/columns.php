<?php

declare(strict_types=1);

use App\Models\Customer;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Alignment;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\VerticalAlignment;
use Halogen\Table\Nulls;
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
    'tables/column-basics/2' => Table::make([
        // #region tables/column-basics/2
        TextColumn::count($customer->orders)->label('Orders'),
        // #endregion tables/column-basics/2
    ]),
    'tables/column-basics/3' => Table::make([
        TextColumn::make($order->number),
        // #region tables/column-basics/3
        TextColumn::make($order->total)->money('USD')->headerTooltip('Shipping included'),
        // #endregion tables/column-basics/3
    ]),
    'tables/column-basics/9' => Table::make([
        // #region tables/column-basics/9
        TextColumn::sum($customer->orders->total)->money('USD')->visibleFor('viewRevenue'),
        // #endregion tables/column-basics/9
    ]),
    'tables/column-basics/10' => Table::make([
        TextColumn::make($customer->name),
        // #region tables/column-basics/10
        TextColumn::make($customer->phone)->hidden(),
        // #endregion tables/column-basics/10
    ]),
    'tables/column-basics/11' => Table::make([
        TextColumn::make($customer->name),
        // #region tables/column-basics/11
        TextColumn::make($customer->country)->visibleFrom(ContainerSize::Md),
        // #endregion tables/column-basics/11
    ]),
    'tables/column-basics/14' => Table::make([
        TextColumn::make($order->notes)->wrap(),
        // #region tables/column-basics/14
        TextColumn::make($order->number)->width('8rem'),
        // #endregion tables/column-basics/14
    ]),
    'tables/column-basics/12' => Table::make([
        TextColumn::make($customer->name),
        // #region tables/column-basics/12
        TextColumn::count($customer->orders)->alignment(Alignment::End),
        // #endregion tables/column-basics/12
    ]),
    'tables/column-basics/18' => Table::make([
        // #region tables/column-basics/18
        TextColumn::make($customer->email)->urlUsing(fn (Customer $customer): string => "mailto:{$customer->email}"),
        // #endregion tables/column-basics/18
    ]),
    'tables/column-basics/19' => Table::make([
        // #region tables/column-basics/19
        TextColumn::relationship($order->customer->name)->urlToRelated()->openUrlInNewTab(),
        // #endregion tables/column-basics/19
    ]),
    'tables/column-basics/4' => Table::make([
        // #region tables/column-basics/4
        TextColumn::make($customer->name),
        TextColumn::count($customer->orders)->label('Number of orders placed')->width('1%')->wrapHeader(),
        // #endregion tables/column-basics/4
    ]),
    'tables/column-basics/13' => Table::make([
        TextColumn::make($order->notes)->wrap()->width('16rem'),
        // #region tables/column-basics/13
        TextColumn::make($order->placed_at)->dateTime()->verticalAlignment(VerticalAlignment::Start),
        // #endregion tables/column-basics/13
    ]),
    'tables/column-basics/15' => Table::make([
        TextColumn::make($order->number),
        // #region tables/column-basics/15
        TextColumn::make($order->notes)->lineClamp(2)->grow(),
        // #endregion tables/column-basics/15
    ]),
    'tables/column-basics/17' => Table::make([
        // #region tables/column-basics/17
        TextColumn::make($order->number)->cardTitle(),
        TextColumn::make($order->shipping_country)->cardDescription(),
        TextColumn::make($order->status)->badge()->cardBadge(),
        TextColumn::make($order->total)->money('USD')->cardMeta(),
        // #endregion tables/column-basics/17
    ]),
    'tables/column-basics/16' => Table::make([
        // #region tables/column-basics/16
        TextColumn::make($order->shipped_at)->dateTime()->sortable()->sortNulls(Nulls::First),
        // #endregion tables/column-basics/16
    ]),
];
