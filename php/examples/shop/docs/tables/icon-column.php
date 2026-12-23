<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Models\Order;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Table\IconColumn;
use Halogen\Table\Table;

$order = new Columns(Order::class);
$product = new Columns(Product::class);

return [
    'tables/icon-column/3' => Table::make([
        // #region tables/icon-column/3
        IconColumn::make($order->status)->icons([
            'pending' => Icon::Clock,
            'shipped' => Icon::Truck,
            'processing' => Icon::Package,
        ]),
        // #endregion tables/icon-column/3
    ]),
    'tables/icon-column/6' => Table::make([
        // #region tables/icon-column/6
        IconColumn::boolean($product->featured),
        // #endregion tables/icon-column/6
    ]),
    'tables/icon-column/7' => Table::make([
        // #region tables/icon-column/7
        IconColumn::boolean($product->featured)->trueIcon(Icon::Star),
        // #endregion tables/icon-column/7
    ]),
    'tables/icon-column/8' => Table::make([
        // #region tables/icon-column/8
        IconColumn::boolean($product->featured)->falseIcon(Icon::Minus),
        // #endregion tables/icon-column/8
    ]),
    'tables/icon-column/9' => Table::make([
        // #region tables/icon-column/9
        IconColumn::boolean($product->featured)->trueColor(Color::Warning),
        // #endregion tables/icon-column/9
    ]),
    'tables/icon-column/10' => Table::make([
        // #region tables/icon-column/10
        IconColumn::boolean($product->featured)->falseColor(Color::Danger),
        // #endregion tables/icon-column/10
    ]),
    'tables/icon-column/labels' => Table::make([
        // #region tables/icon-column/labels
        IconColumn::boolean($product->featured)->labels([true => 'Featured', false => 'Standard']),
        // #endregion tables/icon-column/labels
    ]),
    'tables/icon-column/icon-only' => Table::make([
        // #region tables/icon-column/icon-only
        IconColumn::boolean($product->featured)
            ->labels([true => 'Featured', false => 'Standard'])
            ->iconOnly(),
        // #endregion tables/icon-column/icon-only
    ]),
    'tables/icon-column/1' => Table::make([
        // #region tables/icon-column/1
        IconColumn::make($order->status)
            ->icons(OrderStatus::icons())
            ->colors(OrderStatus::colors()),
        // #endregion tables/icon-column/1
    ]),
    'tables/icon-column/4' => Table::make([
        // #region tables/icon-column/4
        IconColumn::make($order->status)
            ->icons(OrderStatus::icons())
            ->colors(['pending' => Color::Warning]),
        // #endregion tables/icon-column/4
    ]),
    'tables/icon-column/14' => Table::make([
        // #region tables/icon-column/14
        IconColumn::make($order->status)->icons(OrderStatus::icons())->sortable(),
        // #endregion tables/icon-column/14
    ]),
];
