<?php

declare(strict_types=1);

namespace Docs\Tables\Tabs;

// #region tables/saved-views/tabs-1
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Tab;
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
        return Form::make([TextInput::make($order->number)->required()]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([TextColumn::make($order->number)->searchable()])->tabs([
            Tab::make('all'),
            Tab::make('pending')->filter($order->status, OrderStatus::Pending),
            Tab::make('shipped')->filter($order->status, OrderStatus::Shipped),
        ]);
    }
}
// #endregion tables/saved-views/tabs-1
