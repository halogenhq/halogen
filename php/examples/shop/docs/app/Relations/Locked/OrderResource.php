<?php

declare(strict_types=1);

namespace Docs\Relations\Locked;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    protected string $model = Order::class;

    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    // #region resources/managing-relationships/locked
    public function formLocked(Model $order): ?string
    {
        return $order->status === OrderStatus::Delivered
            ? "This order was delivered, so it can't change."
            : null;
    }
    // #endregion resources/managing-relationships/locked

    public function form(Columns $order): Form
    {
        return Form::make([TextInput::make($order->number)->required()->maxLength(20)]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([TextColumn::make($order->number)->searchable()]);
    }
}
