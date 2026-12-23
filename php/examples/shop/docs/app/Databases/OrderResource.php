<?php

declare(strict_types=1);

namespace Docs\Databases;

// #region reference/databases/2
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Collation;
use Halogen\Table\Nulls;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    protected string $model = Order::class;

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)
                ->sortable()
                ->searchable()
                ->withoutSearchFolding()
                ->sortCollation(Collation::Binary),
            TextColumn::make($order->shipped_at)
                ->dateTime()
                ->sortable()
                ->sortNulls(Nulls::First),
        ]);
    }
}
// #endregion reference/databases/2
