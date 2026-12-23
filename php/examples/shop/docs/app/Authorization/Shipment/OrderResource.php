<?php

declare(strict_types=1);

namespace Docs\Authorization\Shipment;

use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Section;
use Halogen\Form\Select;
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

    // #region users-and-access/authorization/field-authorization-3
    public function form(Columns $order): Form
    {
        return Form::make([
            Section::make('Shipment')->visibleFor('setStatus')->schema([
                Select::enum($order->status),
                DateTimePicker::make($order->shipped_at),
            ]),
        ]);
    }
    // #endregion users-and-access/authorization/field-authorization-3

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }
}
