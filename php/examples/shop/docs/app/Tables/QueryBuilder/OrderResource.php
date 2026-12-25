<?php

declare(strict_types=1);

namespace Docs\Tables\QueryBuilder;

// #region tables/filters/query-builder-1
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\DateConstraint;
use Halogen\Table\QueryBuilder;
use Halogen\Table\SelectConstraint;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextConstraint;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    protected string $model = Order::class;

    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number),
        ])->filters([
            QueryBuilder::make()->label('Rules')->constraints([
                TextConstraint::make($order->shipping_country)->label('Ships to'),
                SelectConstraint::enum($order->status),
                DateConstraint::make($order->placed_at)->label('Placed'),
            ]),
        ]);
    }
}
// #endregion tables/filters/query-builder-1
