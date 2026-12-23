<?php

declare(strict_types=1);

use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Schema\QueryOperator;
use Halogen\Table\BooleanConstraint;
use Halogen\Table\DateConstraint;
use Halogen\Table\NumberConstraint;
use Halogen\Table\QueryBuilder;
use Halogen\Table\RelationshipConstraint;
use Halogen\Table\SelectConstraint;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextConstraint;

$order = new Columns(Order::class);
$product = new Columns(Product::class);
$customer = new Columns(Customer::class);

return [
    'tables/filters/query-builder-1' => Table::make([TextColumn::make($order->number)])->filters([
        // #region tables/filters/query-builder-1
        QueryBuilder::make()->label('Rules')->constraints([
            TextConstraint::make($order->shipping_country)->label('Ships to'),
            SelectConstraint::enum($order->status),
            DateConstraint::make($order->placed_at)->label('Placed'),
        ]),
        // #endregion tables/filters/query-builder-1
    ]),
    'tables/query-builder/text' => Table::make([TextColumn::make($customer->name)])->filters([
        QueryBuilder::make()->constraints([
            // #region tables/query-builder/text
            TextConstraint::make($customer->email),
            // #endregion tables/query-builder/text
        ]),
    ]),
    'tables/filters/query-builder-4' => Table::make([TextColumn::make($customer->name)])->filters([
        QueryBuilder::make()->constraints([
            // #region tables/filters/query-builder-4
            TextConstraint::make($customer->email)->operators(QueryOperator::EndsWith, QueryOperator::Equals),
            // #endregion tables/filters/query-builder-4
        ]),
    ]),
    'tables/query-builder/number' => Table::make([TextColumn::make($product->name)])->filters([
        QueryBuilder::make()->constraints([
            // #region tables/query-builder/number
            NumberConstraint::make($product->stock),
            // #endregion tables/query-builder/number
        ]),
    ]),
    'tables/query-builder/date' => Table::make([TextColumn::make($order->number)])->filters([
        QueryBuilder::make()->constraints([
            // #region tables/query-builder/date
            DateConstraint::make($order->placed_at)->label('Placed'),
            // #endregion tables/query-builder/date
        ]),
    ]),
    'tables/filters/query-builder-5' => Table::make([TextColumn::make($product->name)])->filters([
        QueryBuilder::make()->constraints([
            // #region tables/filters/query-builder-5
            BooleanConstraint::make($product->featured)->label('Home page'),
            // #endregion tables/filters/query-builder-5
        ]),
    ]),
    'tables/query-builder/select' => Table::make([TextColumn::make($order->number)])->filters([
        QueryBuilder::make()->constraints([
            // #region tables/query-builder/select
            SelectConstraint::make($order->status)->options([
                'pending' => 'Waiting for payment',
                'processing' => 'Being packed',
            ]),
            // #endregion tables/query-builder/select
        ]),
    ]),
    'tables/query-builder/relationship' => Table::make([TextColumn::make($customer->name)])->filters([
        QueryBuilder::make()->constraints([
            // #region tables/query-builder/relationship
            RelationshipConstraint::make($customer->orders),
            // #endregion tables/query-builder/relationship
        ]),
    ]),
    'tables/query-builder/nullable' => Table::make([TextColumn::make($customer->name)])->filters([
        QueryBuilder::make()->constraints([
            // #region tables/query-builder/nullable
            SelectConstraint::make($customer->region)
                ->options(['CA' => 'California', 'NY' => 'New York'])
                ->nullable(),
            // #endregion tables/query-builder/nullable
        ]),
    ]),
    'tables/filters/query-builder-3' => Table::make([TextColumn::make($product->name)])->filters([
        // #region tables/filters/query-builder-3
        QueryBuilder::make()
            ->constraints([
                NumberConstraint::make($product->stock),
                BooleanConstraint::make($product->featured),
            ])
            ->maxRules(10)
            ->maxDepth(2),
        // #endregion tables/filters/query-builder-3
    ]),
];
