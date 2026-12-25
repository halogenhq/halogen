<?php

declare(strict_types=1);

namespace Docs\Hooks\Extra;

// #region forms/field-basics/extra-inputs-1
use App\Mail\OrderConfirmation;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Mail;
use SensitiveParameter;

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
            TextInput::make($order->number)->prefix('#')->required()->maxLength(20),
            Select::relationship($order->customer->name)->searchable()->required(),
            TextInput::make($order->total)->prefix('$')->required()->minValue(0),
            TextInput::make($order->shipping_country)->required()->maxLength(100),
            DateTimePicker::make($order->placed_at)->required(),
            Toggle::make($order->input('send_confirmation'))
                ->label('Email the customer a confirmation')
                ->default(true)
                ->visibleOn(Operation::Create),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }

    #[\Override]
    public function onInputs(Model $order, #[SensitiveParameter] array $inputs): void
    {
        if ($order->wasRecentlyCreated && ($inputs['send_confirmation'] ?? false)) {
            Mail::to($order->customer)->queue((new OrderConfirmation($order))->afterCommit());
        }
    }
}
// #endregion forms/field-basics/extra-inputs-1
