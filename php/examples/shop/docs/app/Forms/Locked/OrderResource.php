<?php

declare(strict_types=1);

namespace Docs\Forms\Locked;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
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

    // #region forms/expressions/9
    public function form(Columns $order): Form
    {
        return Form::make([
            Select::enum($order->status),
            TextInput::make($order->number)->required(),
        ]);
    }

    public function formLocked(Model $record): ?string
    {
        return match ($record->status) {
            OrderStatus::Delivered => "This order was delivered, so it can't change.",
            OrderStatus::Cancelled => "This order was cancelled, so it can't change.",
            default => null,
        };
    }
    // #endregion forms/expressions/9

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }
}
