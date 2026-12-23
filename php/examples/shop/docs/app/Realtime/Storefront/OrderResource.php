<?php

declare(strict_types=1);

namespace Docs\Realtime\Storefront;

use App\Events\OrderPlaced;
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
            TextInput::make($order->number)->required()->maxLength(20),
        ]);
    }

    // #region panels/realtime/live-data-3
    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number),
            TextColumn::make($order->status)->badge(),
        ])
            // Orders arrive from the storefront while the team works the list.
            ->liveOnChannel(OrderPlaced::class, 'storefront.orders');
    }
    // #endregion panels/realtime/live-data-3
}
