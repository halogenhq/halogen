<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$order = new Columns(Order::class);
$customer = new Columns(Customer::class);
$product = new Columns(Product::class);

return [
    'tables/text-column/1' => Table::make([
        // #region tables/text-column/1
        TextColumn::make($order->number),
        // #endregion tables/text-column/1
    ]),
    'tables/text-column/10' => Table::make([
        // #region tables/text-column/10
        TextColumn::make($order->number)->prefix('#'),
        // #endregion tables/text-column/10
    ]),
    'tables/text-column/11' => Table::make([
        // #region tables/text-column/11
        TextColumn::make($product->name),
        TextColumn::make($product->stock)->numeric(0)->suffix(' units'),
        // #endregion tables/text-column/11
    ]),
    'tables/text-column/12' => Table::make([
        // #region tables/text-column/12
        TextColumn::make($order->shipped_at)->dateTime()->placeholder('Not shipped'),
        // #endregion tables/text-column/12
    ]),
    'tables/text-column/13' => Table::make([
        // #region tables/text-column/13
        TextColumn::make($customer->phone)->default('Not given'),
        // #endregion tables/text-column/13
    ]),
    'tables/text-column/24' => Table::make([
        // #region tables/text-column/24
        TextColumn::make($product->status)->badge(),
        // #endregion tables/text-column/24
    ]),
    'tables/text-column/25' => Table::make([
        // #region tables/text-column/25
        TextColumn::make($customer->country)->badge()->color(Color::Info),
        // #endregion tables/text-column/25
    ]),
    'tables/text-column/26' => Table::make([
        // #region tables/text-column/26
        TextColumn::make($order->status)
            ->badge()
            ->labels(OrderStatus::labels())
            ->colors(OrderStatus::colors()),
        // #endregion tables/text-column/26
    ]),
    'tables/text-column/21' => Table::make([
        // #region tables/text-column/21
        TextColumn::make($order->shipping_country)->icon(Icon::MapPin),
        // #endregion tables/text-column/21
    ]),
    'tables/text-column/text-formatting-13' => Table::make([
        TextColumn::make($product->name),
        // #region tables/text-column/text-formatting-13
        TextColumn::make($product->stock)->numeric(0),
        // #endregion tables/text-column/text-formatting-13
    ]),
    'tables/text-column/text-formatting-14' => Table::make([
        TextColumn::make($product->name),
        // #region tables/text-column/text-formatting-14
        TextColumn::make($product->price)->money('USD'),
        // #endregion tables/text-column/text-formatting-14
    ]),
    'tables/text-column/text-formatting-2' => Table::make([
        // #region tables/text-column/text-formatting-2
        TextColumn::make($customer->created_at)->label('Customer since')->date(),
        // #endregion tables/text-column/text-formatting-2
    ]),
    'tables/text-column/text-formatting-3' => Table::make([
        // #region tables/text-column/text-formatting-3
        TextColumn::make($order->placed_at)->dateTime(),
        // #endregion tables/text-column/text-formatting-3
    ]),
    'tables/text-column/text-formatting-5' => Table::make([
        // #region tables/text-column/text-formatting-5
        TextColumn::make($order->placed_at)->since(),
        // #endregion tables/text-column/text-formatting-5
    ]),
    'tables/text-column/text-formatting-phone' => Table::make([
        // #region tables/text-column/text-formatting-phone
        TextColumn::make($customer->phone)->phone(),
        // #endregion tables/text-column/text-formatting-phone
    ]),
    'tables/text-column/text-formatting-country-name' => Table::make([
        // #region tables/text-column/text-formatting-country-name
        TextColumn::make($customer->country)->countryName(),
        // #endregion tables/text-column/text-formatting-country-name
    ]),
    'tables/text-column/14' => Table::make([
        // #region tables/text-column/14
        TextColumn::make($order->notes)->limit(60),
        // #endregion tables/text-column/14
    ]),
    'tables/text-column/16' => Table::make([
        // #region tables/text-column/16
        TextColumn::make($order->notes)->wrap(),
        // #endregion tables/text-column/16
    ]),
    'tables/text-column/17' => Table::make([
        // #region tables/text-column/17
        TextColumn::make($order->notes)->lineClamp(2),
        // #endregion tables/text-column/17
    ]),
    'tables/text-column/5' => Table::make([
        // #region tables/text-column/5
        TextColumn::make($customer->name)->searchable(),
        // #endregion tables/text-column/5
    ]),
    'tables/text-column/23' => Table::make([
        // #region tables/text-column/23
        TextColumn::make($order->total)->money('USD')->tooltip('Shipping included'),
        // #endregion tables/text-column/23
    ]),
    'tables/text-column/22' => Table::make([
        // #region tables/text-column/22
        TextColumn::make($product->sku)->copyable(),
        // #endregion tables/text-column/22
    ]),
];
