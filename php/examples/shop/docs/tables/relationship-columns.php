<?php

declare(strict_types=1);

use App\Admin\Plugins\ReorderPoints;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Docs\Tables\RelationshipColumns\OrderResource;
use Docs\Tables\Tracking;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$customer = new Columns(Customer::class);
$order = new Columns(Order::class);
$product = new Columns(Product::class);

// #region tables/relationship-columns/8
// The store's fraud rules, which take a while to run over an order.
$fraudRisk = fn (Order $order): string => match (true) {
    in_array($order->shipping_country, ['US', 'CA'], true) => 'Low',
    $order->gift_wrap => 'Review',
    default => 'Medium',
};

$checked = Table::make([
    TextColumn::make($order->number),
    TextColumn::computed('fraud_risk', $fraudRisk)->label('Fraud risk')->lazy(),
]);
// #endregion tables/relationship-columns/8

return [
    'tables/relationship-columns/1' => (new OrderResource)->table($order),
    'tables/relationship-columns/2' => Table::make([
        // #region tables/relationship-columns/2
        TextColumn::relationship($order->customer->name)->label('Customer'),
        // #endregion tables/relationship-columns/2
    ]),
    'tables/relationship-columns/list' => Table::make([
        TextColumn::make($customer->name),
        // #region tables/relationship-columns/list
        TextColumn::relationship($customer->orders->number)->label('Orders')->limitList(2),
        // #endregion tables/relationship-columns/list
    ]),
    'tables/relationship-columns/3' => Table::make([
        // #region tables/relationship-columns/3
        TextColumn::count($customer->orders)->label('Orders')->sortable(),
        // #endregion tables/relationship-columns/3
    ]),
    'tables/relationship-columns/5' => Table::make([
        // #region tables/relationship-columns/5
        TextColumn::sum($customer->orders->total)->label('Spent')->money('USD'),
        // #endregion tables/relationship-columns/5
    ]),
    'tables/relationship-columns/sort-total' => Table::make([
        // #region tables/relationship-columns/sort-total
        TextColumn::sum($customer->orders->total)->label('Spent')->money('USD')->sortable(),
        // #endregion tables/relationship-columns/sort-total
    ]),
    'tables/relationship-columns/open-orders-column' => Table::make([
        // #region tables/relationship-columns/open-orders-column
        TextColumn::count($customer->openOrders)->label('Open orders')->sortable(),
        // #endregion tables/relationship-columns/open-orders-column
    ]),
    'tables/relationship-columns/6' => Table::make([
        // #region tables/relationship-columns/6
        TextColumn::avg($customer->orders->total)->label('Average order')->money('USD'),
        // #endregion tables/relationship-columns/6
    ]),
    'tables/relationship-columns/max' => Table::make([
        // #region tables/relationship-columns/max
        TextColumn::min($customer->orders->placed_at)->label('First order')->date(),
        TextColumn::max($customer->orders->placed_at)->label('Last order')->date(),
        // #endregion tables/relationship-columns/max
    ]),
    'tables/relationship-columns/7' => Table::make([
        // #region tables/relationship-columns/7
        TextColumn::computed('contact', fn (Customer $customer): string => $customer->phone ?? $customer->email)
            ->sortableBy($customer->email)
            ->searchableBy($customer->phone, $customer->email),
        // #endregion tables/relationship-columns/7
    ]),
    'tables/relationship-columns/peek' => Table::make([
        TextColumn::make($order->number),
        // #region tables/relationship-columns/peek
        TextColumn::relationship($order->customer->name)->label('Customer')->peek(),
        // #endregion tables/relationship-columns/peek
    ]),
    'tables/relationship-columns/peek-with' => Table::make([
        TextColumn::make($order->number),
        // #region tables/relationship-columns/peek-with
        TextColumn::relationship($order->customer->name)
            ->label('Customer')
            ->peekUsing(Customer::class, fn (Columns $customer): array => [
                $customer->email,
                $customer->phone,
                $customer->country,
            ]),
        // #endregion tables/relationship-columns/peek-with
    ]),
    'tables/relationship-columns/8' => $checked,
    'tables/relationship-columns/10' => Table::make([
        TextColumn::make($order->number),
        // #region tables/relationship-columns/10
        TextColumn::loaded('delivery', Tracking::deliveries(...))->placeholder('Not with the carrier'),
        // #endregion tables/relationship-columns/10
    ]),
    'tables/relationship-columns/related' => Table::make([
        TextColumn::make($product->name),
        // #region tables/relationship-columns/related
        TextColumn::loaded('reorder_below', (new ReorderPoints)->load(...))
            ->label('Reorder below')
            ->placeholder('Default'),
        // #endregion tables/relationship-columns/related
    ]),
];
