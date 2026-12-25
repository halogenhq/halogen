<?php

declare(strict_types=1);

namespace Docs\Tables\IconColumn;

// #region tables/icon-column/3
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\IconColumn;
use Halogen\Table\Table;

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
            IconColumn::make($order->status)->icons([
                'pending' => Icon::Clock,
                'shipped' => Icon::Truck,
                'processing' => Icon::Package,
            ]),
        ]);
    }
}
// #endregion tables/icon-column/3
