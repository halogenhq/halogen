<?php

declare(strict_types=1);

namespace Docs\Authorization;

use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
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

    // #region users-and-access/authorization/field-authorization-1
    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required()->maxLength(20),
            Select::enum($order->status)->editableFor('setStatus'),
            DateTimePicker::make($order->shipped_at)->visibleFor('setStatus'),
        ]);
    }
    // #endregion users-and-access/authorization/field-authorization-1

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }

    // #region users-and-access/authorization/field-authorization-4
    #[\Override]
    public function mutateBeforeCreate(array $attributes): array
    {
        return [...$attributes, 'placed_at' => now()];
    }
    // #endregion users-and-access/authorization/field-authorization-4
}
