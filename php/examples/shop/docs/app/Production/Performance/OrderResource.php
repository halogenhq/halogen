<?php

declare(strict_types=1);

namespace Docs\Production\Performance;

// #region test-and-deploy/performance/1
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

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
            TextColumn::make($order->placed_at)->dateTime()->sortable(),
        ])
            ->defaultSort($order->placed_at, SortDirection::Descending)
            ->simplePaginate();
    }
}
// #endregion test-and-deploy/performance/1
