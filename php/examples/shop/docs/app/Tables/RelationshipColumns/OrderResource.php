<?php

declare(strict_types=1);

namespace Docs\Tables\RelationshipColumns;

// #region tables/relationship-columns/1
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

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
            TextColumn::make($order->number)->searchable(),
            TextColumn::relationship($order->customer->name)->label('Customer')->sortable()->searchable(),
            TextColumn::count($order->items)->label('Lines')->sortable(),
            TextColumn::sum($order->items->quantity)->label('Units'),
        ]);
    }
}
// #endregion tables/relationship-columns/1
