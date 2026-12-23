<?php

declare(strict_types=1);

namespace Docs\Forms\Live;

use App\Models\Customer;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\FormState;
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

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required(),
            Select::relationship($order->customer->name)
                ->required()
                ->afterStateUpdated(fn (FormState $state) => $state->set(
                    $order->shipping_country,
                    Customer::query()->find($state->get($order->customer_id))?->country,
                )),
            TextInput::make($order->shipping_country)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }
}
