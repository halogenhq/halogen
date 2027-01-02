<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;

$order = new Columns(Order::class);
$customer = new Columns(Customer::class);
$product = new Columns(Product::class);

// #region tables/saved-views/tabs-4
$orders = Table::make([TextColumn::make($order->number), TextColumn::make($order->status)])
    ->tabs([
        Tab::make('pending')->filter($order->status, OrderStatus::Pending),
        Tab::make('all'),
    ])
    ->defaultTab('all');
// #endregion tables/saved-views/tabs-4

// #region tables/saved-views/views
$totals = Table::make([
    TextColumn::make($order->number)->searchable(),
    TextColumn::make($order->shipping_country)->label('Ships to')->sortable(),
    TextColumn::make($order->total)->money('USD')->sortable(),
]);
// #endregion tables/saved-views/views

// #region tables/saved-views/5
$customers = Table::make([TextColumn::make($customer->name)])
    ->withoutSavedViews()
    ->withoutQueryPersistence();
// #endregion tables/saved-views/5

return [
    'tables/saved-views/tabs-2' => Table::make([TextColumn::make($order->number)])->tabs([
        // #region tables/saved-views/tabs-2
        Tab::make('to_ship')
            ->label('Waiting to ship')
            ->filter($order->status, [OrderStatus::Pending, OrderStatus::Processing])
            ->filter($order->shipped_at, null),
        // #endregion tables/saved-views/tabs-2
    ]),
    'tables/saved-views/tabs-bounds' => Table::make([TextColumn::make($order->number)])->tabs([
        // #region tables/saved-views/tabs-bounds
        Tab::make('medium')
            ->label('$100 to $500')
            ->queryUsing(fn (Builder $query) => $query->where('total', '>=', 100)->where('total', '<', 500)),
        Tab::make('large')
            ->label('$500 and more')
            ->queryUsing(fn (Builder $query) => $query->where('total', '>=', 500)),
        // #endregion tables/saved-views/tabs-bounds
    ]),
    'tables/saved-views/tabs-3' => Table::make([TextColumn::make($order->number)])->tabs([
        // #region tables/saved-views/tabs-3
        Tab::make('late')
            ->filter($order->shipped_at, null)
            ->queryUsing(fn (Builder $query) => $query->where('placed_at', '<', now()->subDays(3))),
        // #endregion tables/saved-views/tabs-3
    ]),
    'tables/saved-views/tabs-badge' => Table::make([TextColumn::make($order->number)])->tabs([
        Tab::make('all'),
        // #region tables/saved-views/tabs-badge
        Tab::make('pending')
            ->filter($order->status, OrderStatus::Pending)
            ->icon(Icon::Clock)
            ->badgeCount()
            ->badgeColor(Color::Warning),
        // #endregion tables/saved-views/tabs-badge
    ]),
    'tables/saved-views/tabs-visible-for' => Table::make([TextColumn::make($product->name)])->tabs([
        // #region tables/saved-views/tabs-visible-for
        Tab::make('missing_cost')
            ->filter($product->cost, null)
            ->visibleFor('viewCost'),
        // #endregion tables/saved-views/tabs-visible-for
    ]),
    'tables/saved-views/tabs-4' => $orders,
    'tables/saved-views/views' => $totals,
    'tables/saved-views/5' => $customers,
];
