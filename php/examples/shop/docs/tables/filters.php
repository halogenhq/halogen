<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;

$order = new Columns(Order::class);
$product = new Columns(Product::class);
$customer = new Columns(Customer::class);

return [
    'tables/filters/select-filter-3' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/select-filter-3
        SelectFilter::make($order->status)->options([
            'pending' => 'Waiting for payment',
            'processing' => 'Being packed',
        ]),
        // #endregion tables/filters/select-filter-3
    ]),
    'tables/filters/select-filter-enum' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/select-filter-enum
        SelectFilter::enum($order->status),
        // #endregion tables/filters/select-filter-enum
    ]),
    'tables/filters/select-filter-4' => Table::make([TextColumn::make($product->name)])->filters([
        // #region tables/filters/select-filter-4
        SelectFilter::enum($product->status)->multiple(),
        // #endregion tables/filters/select-filter-4
    ]),
    'tables/filters/select-filter-placeholder' => Table::make([TextColumn::make($product->name)])->filters([
        // #region tables/filters/select-filter-placeholder
        SelectFilter::enum($product->status)->placeholder('Any status'),
        // #endregion tables/filters/select-filter-placeholder
    ]),
    'tables/filters/select-filter-5' => Table::make([TextColumn::make($customer->name)])->filters([
        // #region tables/filters/select-filter-5
        SelectFilter::make($customer->region)
            ->options(['CA' => 'California', 'NY' => 'New York', 'TX' => 'Texas'])
            ->emptyOption()
            ->emptyOptionLabel('No region'),
        // #endregion tables/filters/select-filter-5
    ]),
    'tables/filters/select-filter-1' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/select-filter-1
        SelectFilter::relationship($order->customer->name),
        // #endregion tables/filters/select-filter-1
    ]),
    'tables/filters/select-filter-7' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/select-filter-7
        SelectFilter::relationship($order->customer->name)->searchable()->preload(),
        // #endregion tables/filters/select-filter-7
    ]),
    'tables/filters/ternary-filter-3' => Table::make([TextColumn::make($product->name)])->filters([
        // #region tables/filters/ternary-filter-3
        TernaryFilter::make($product->featured),
        // #endregion tables/filters/ternary-filter-3
    ]),
    'tables/filters/ternary-filter-1' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/ternary-filter-1
        TernaryFilter::nullable($order->shipped_at)
            ->label('Shipped')
            ->placeholder('Shipped or not')
            ->trueLabel('Shipped')
            ->falseLabel('Not shipped yet'),
        // #endregion tables/filters/ternary-filter-1
    ]),
    'tables/filters/select-filter-6' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/select-filter-6
        SelectFilter::enum($order->status)->multiple()->default(OrderStatus::Pending, OrderStatus::Processing),
        // #endregion tables/filters/select-filter-6
    ]),
    'tables/filters/ternary-filter-default' => Table::make([TextColumn::make($product->name)])->filters([
        // #region tables/filters/ternary-filter-default
        TernaryFilter::make($product->featured)->default(true),
        // #endregion tables/filters/ternary-filter-default
    ]),
    'tables/filters/name' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/name
        SelectFilter::enum($order->status),
        SelectFilter::enum($order->status)->name('any_status')->label('Any status')->multiple(),
        // #endregion tables/filters/name
    ]),
];
