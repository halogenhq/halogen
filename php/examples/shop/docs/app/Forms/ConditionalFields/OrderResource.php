<?php

declare(strict_types=1);

namespace Docs\Forms\ConditionalFields;

// #region forms/expressions/1
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

use function Halogen\Form\field;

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
            Select::enum($order->status),
            DateTimePicker::make($order->shipped_at)
                ->visibleWhen(field($order->status)->isIn([OrderStatus::Shipped, OrderStatus::Delivered])),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number),
        ]);
    }
}
// #endregion forms/expressions/1
