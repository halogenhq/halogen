<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use App\Models\User;
use Docs\Tables\Filters\CustomerOrders;
use Docs\Tables\Filters\OrderResource;
use Docs\Tables\Filters\PriceRange;
use Halogen\Eloquent\Columns;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Schema\DateRange;
use Halogen\Schema\FiltersLayout;
use Halogen\Schema\Width;
use Halogen\Table\ChosenPeriod;
use Halogen\Table\DateFilter;
use Halogen\Table\FiltersGrid;
use Halogen\Table\FiltersSection;
use Halogen\Table\FormFilter;
use Halogen\Table\Indicator;
use Halogen\Table\QueryFilter;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;

require_once dirname(__DIR__).'/app/countries.php';

$order = new Columns(Order::class);
$product = new Columns(Product::class);
$customer = new Columns(Customer::class);

// #region tables/filters/always-visible
$busyOrders = Table::make([TextColumn::make($order->number)])->filters([
    SelectFilter::enum($order->status)->alwaysVisible(),
    DateFilter::make($order->placed_at)->label('Placed'),
    TernaryFilter::nullable($order->shipped_at)->label('Shipped'),
]);
// #endregion tables/filters/always-visible

// #region tables/filters/promoted
$ordersByStatus = Table::make([TextColumn::make($order->number)])->filters([
    SelectFilter::enum($order->status)->promoted(),
    DateFilter::make($order->placed_at)->label('Placed'),
    TernaryFilter::nullable($order->shipped_at)->label('Shipped'),
]);
// #endregion tables/filters/promoted

// #region tables/filters/filter-layout-1
$inModal = Table::make([TextColumn::make($order->number)])
    ->filters([
        SelectFilter::enum($order->status),
        DateFilter::make($order->placed_at)->label('Placed'),
        TernaryFilter::nullable($order->shipped_at)->label('Shipped'),
    ])
    ->filtersLayout(FiltersLayout::Modal);
// #endregion tables/filters/filter-layout-1

// #region tables/filters/filter-layout-2
$aboveOrders = Table::make([TextColumn::make($order->number)])
    ->filters([
        SelectFilter::enum($order->status),
        DateFilter::make($order->placed_at)->label('Placed'),
        TernaryFilter::nullable($order->shipped_at)->label('Shipped'),
    ])
    ->filtersLayout(FiltersLayout::BeforeContentCollapsible);
// #endregion tables/filters/filter-layout-2

// #region tables/filters/form-columns
$inColumns = Table::make([TextColumn::make($order->number)])
    ->filters([
        SelectFilter::enum($order->status),
        DateFilter::make($order->placed_at)->label('Placed'),
        TernaryFilter::nullable($order->shipped_at)->label('Shipped'),
    ])
    ->filtersLayout(FiltersLayout::AboveContent)
    ->filtersFormColumns(3);
// #endregion tables/filters/form-columns

// #region tables/filters/filter-layout-4
$responsive = Table::make([TextColumn::make($order->number)])
    ->filters([
        SelectFilter::enum($order->status),
        DateFilter::make($order->placed_at)->label('Placed'),
        TernaryFilter::nullable($order->shipped_at)->label('Shipped'),
    ])
    ->filtersLayout(FiltersLayout::AboveContent)
    ->filtersFormColumns(['default' => 1, 'sm' => 2, 'lg' => 3]);
// #endregion tables/filters/filter-layout-4

// #region tables/filters/filter-layout-5
$inWideModal = Table::make([TextColumn::make($order->number)])
    ->filters([
        SelectFilter::enum($order->status),
        DateFilter::make($order->placed_at)->label('Placed'),
        TernaryFilter::nullable($order->shipped_at)->label('Shipped'),
    ])
    ->filtersLayout(FiltersLayout::Modal)
    ->filtersFormWidth(Width::ThreeXl)
    ->filtersFormMaxHeight('70vh');
// #endregion tables/filters/filter-layout-5

// #region tables/filters/filter-layout-6
$grouped = Table::make([TextColumn::make($product->name)])
    ->filters([
        SelectFilter::enum($product->status),
        TernaryFilter::make($product->featured),
        TernaryFilter::nullable($product->sale_price)->label('On sale'),
        TernaryFilter::nullable($product->manual)->label('Has a manual'),
    ])
    ->filtersLayout(FiltersLayout::Modal)
    ->filtersFormSchema([
        FiltersGrid::make(['status', 'featured'])->columns(2),
        FiltersSection::make('Store page', ['sale_price', 'manual'])
            ->description('What customers see beside the photos.')
            ->columns(2)
            ->collapsible(),
    ]);
// #endregion tables/filters/filter-layout-6

// #region tables/filters/without-deferred-filters
$immediate = Table::make([TextColumn::make($order->number)])
    ->filters([
        SelectFilter::enum($order->status),
        DateFilter::make($order->placed_at)->label('Placed'),
    ])
    ->withoutDeferredFilters();
// #endregion tables/filters/without-deferred-filters

// #region tables/filters/filter-layout-3
$applied = Table::make([TextColumn::make($order->number)])
    ->filters([
        SelectFilter::enum($order->status),
        DateFilter::make($order->placed_at)->label('Placed'),
    ])
    ->filtersLayout(FiltersLayout::AboveContent)
    ->deferFilters();
// #endregion tables/filters/filter-layout-3

// #region tables/filters/query-filter-5
$price = FormFilter::make('price', PriceRange::class, fn (Columns $range): array => [
    TextInput::make($range->min)->label('From')->prefix('$')->numeric()->nullable(),
    TextInput::make($range->max)->label('To')->prefix('$')->numeric()->nullable(),
])->queryUsing(fn (Builder $query, PriceRange $range) => $query
    ->when($range->min !== null, fn (Builder $query) => $query->where('price', '>=', $range->min))
    ->when($range->max !== null, fn (Builder $query) => $query->where('price', '<=', $range->max)));
// #endregion tables/filters/query-filter-5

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
    'tables/filters/options-with' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/options-with
        SelectFilter::make($order->shipping_country)->optionsUsing(
            fn (User $user): array => Order::query()
                ->distinct()
                ->orderBy('shipping_country')
                ->get('shipping_country')
                ->mapWithKeys(fn (Order $order): array => [$order->shipping_country => $order->shipping_country])
                ->all(),
        ),
        // #endregion tables/filters/options-with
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
    'tables/filters/visible-for' => Table::make([TextColumn::make($product->name)])->filters([
        // #region tables/filters/visible-for
        TernaryFilter::nullable($product->cost)
            ->label('Has a cost')
            ->visibleFor('viewCost'),
        // #endregion tables/filters/visible-for
    ]),
    'tables/filters/name' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/name
        SelectFilter::enum($order->status),
        SelectFilter::enum($order->status)->name('any_status')->label('Any status')->multiple(),
        // #endregion tables/filters/name
    ]),
    'tables/filters/1' => (new OrderResource)->table($order),
    'tables/filters/select-filter-8' => Table::make([TextColumn::make($product->name)])->filters([
        // #region tables/filters/select-filter-8
        SelectFilter::relationship($product->category->name)
            ->queryUsing(fn (Builder $query) => $query->whereNotNull('parent_id')),
        // #endregion tables/filters/select-filter-8
    ]),
    'tables/filters/select-filter-9' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/select-filter-9
        SelectFilter::relationship($order->customer->name)
            ->optionLabelUsing(fn (Customer $customer): string => "{$customer->name} ({$customer->email})"),
        // #endregion tables/filters/select-filter-9
    ]),
    'tables/filters/select-filter-customer-country' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/select-filter-customer-country
        SelectFilter::query('customer_country')
            ->label('Customer’s country')
            ->multiple()
            ->searchResultsUsing(countriesMatching(...))
            ->optionLabelsUsing(countryLabels(...))
            ->queryUsing(fn (Builder $query, array $countries) => $query->whereHas(
                'customer',
                fn (Builder $customers) => $customers->whereIn('country', $countries),
            )),
        // #endregion tables/filters/select-filter-customer-country
    ]),
    'tables/filters/ternary-filter-4' => Table::make([TextColumn::make($customer->name)])->filters([
        // #region tables/filters/ternary-filter-4
        TernaryFilter::query('has_orders')
            ->label('Has ordered')
            ->queryUsing(fn (Builder $query, bool $hasOrders) => $hasOrders ? $query->has('orders') : $query->doesntHave('orders')),
        // #endregion tables/filters/ternary-filter-4
    ]),
    'tables/filters/date-filter-1' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/date-filter-1
        DateFilter::make($order->placed_at)->label('Placed'),
        // #endregion tables/filters/date-filter-1
    ]),
    'tables/filters/date-filter-5' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/date-filter-5
        DateFilter::make($order->placed_at)->label('Placed')->time(),
        // #endregion tables/filters/date-filter-5
    ]),
    'tables/filters/date-filter-customer-since' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/date-filter-customer-since
        DateFilter::query('customer_since')
            ->queryUsing(fn (Builder $query, ChosenPeriod $period) => $query->whereHas(
                'customer',
                fn (Builder $customers) => $period->filter($customers, 'created_at'),
            )),
        // #endregion tables/filters/date-filter-customer-since
    ]),
    'tables/filters/date-filter-default' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/date-filter-default
        DateFilter::make($order->placed_at)->label('Placed')->default(DateRange::Last7Days),
        // #endregion tables/filters/date-filter-default
    ]),
    'tables/filters/query-filter-1' => Table::make([TextColumn::make($product->name)])->filters([
        // #region tables/filters/query-filter-1
        QueryFilter::make('low_stock')
            ->label('Low stock')
            ->queryUsing(fn (Builder $query) => $query->where('stock', '<', 10)),
        // #endregion tables/filters/query-filter-1
    ]),
    'tables/filters/query-filter-toggle' => Table::make([TextColumn::make($product->name)])->filters([
        // #region tables/filters/query-filter-toggle
        QueryFilter::make('low_stock')
            ->label('Low stock')
            ->toggle()
            ->queryUsing(fn (Builder $query) => $query->where('stock', '<', 10)),
        // #endregion tables/filters/query-filter-toggle
    ]),
    'tables/filters/query-filter-4' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/query-filter-4
        QueryFilter::make('open')
            ->label('To ship')
            ->default()
            ->queryUsing(fn (Builder $query) => $query->whereIn('status', [OrderStatus::Pending, OrderStatus::Processing])),
        // #endregion tables/filters/query-filter-4
    ]),
    'tables/filters/always-visible' => $busyOrders,
    'tables/filters/promoted' => $ordersByStatus,
    'tables/filters/filter-layout-1' => $inModal,
    'tables/filters/filter-layout-2' => $aboveOrders,
    'tables/filters/form-columns' => $inColumns,
    'tables/filters/filter-layout-4' => $responsive,
    'tables/filters/filter-layout-5' => $inWideModal,
    'tables/filters/filter-layout-6' => $grouped,
    'tables/filters/without-deferred-filters' => $immediate,
    'tables/filters/filter-layout-3' => $applied,
    'tables/filters/query-filter-5' => Table::make([TextColumn::make($product->name)])->filters([$price]),
    'tables/filters/form-relationship' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/form-relationship
        FormFilter::make('orders_of', CustomerOrders::class, fn (Columns $orders): array => [
            Select::relationship($order->customer->name)->label('Customer')->nullable(),
            TextInput::make($orders->min_total)->label('Total from')->prefix('$')->numeric()->nullable(),
        ])->label('Orders of a customer')->queryUsing(fn (Builder $query, CustomerOrders $orders) => $query
            ->when($orders->customer_id, fn (Builder $query, int $customer) => $query->where('customer_id', $customer))
            ->when($orders->min_total, fn (Builder $query, string $total) => $query->where('total', '>=', $total))),
        // #endregion tables/filters/form-relationship
    ]),
    'tables/filters/indicators' => Table::make([TextColumn::make($product->name)])->filters([
        // #region tables/filters/indicators
        FormFilter::make('price', PriceRange::class, fn (Columns $range): array => [
            TextInput::make($range->min)->label('From')->prefix('$')->numeric()->nullable(),
            TextInput::make($range->max)->label('To')->prefix('$')->numeric()->nullable(),
        ])
            ->queryUsing(fn (Builder $query, PriceRange $range) => $query
                ->when($range->min !== null, fn (Builder $query) => $query->where('price', '>=', $range->min))
                ->when($range->max !== null, fn (Builder $query) => $query->where('price', '<=', $range->max)))
            ->indicatorsUsing(fn (PriceRange $range, Columns $columns): array => array_values(array_filter([
                $range->min === null ? null : Indicator::make("From \${$range->min}")->removing($columns->min),
                $range->max === null ? null : Indicator::make("Up to \${$range->max}")->removing($columns->max),
            ]))),
        // #endregion tables/filters/indicators
    ]),
    'tables/filters/indicator-removable' => Table::make([TextColumn::make($product->name)])->filters([
        // #region tables/filters/indicator-removable
        FormFilter::make('price', PriceRange::class, fn (Columns $range): array => [
            TextInput::make($range->min)->label('From')->prefix('$')->numeric()->nullable(),
            TextInput::make($range->max)->label('To')->prefix('$')->numeric()->nullable(),
        ])
            ->queryUsing(fn (Builder $query, PriceRange $range) => $query
                ->when($range->min !== null, fn (Builder $query) => $query->where('price', '>=', $range->min))
                ->when($range->max !== null, fn (Builder $query) => $query->where('price', '<=', $range->max)))
            ->indicatorsUsing(fn (): array => [Indicator::make('In the price range')->removable()]),
        // #endregion tables/filters/indicator-removable
    ]),
];
