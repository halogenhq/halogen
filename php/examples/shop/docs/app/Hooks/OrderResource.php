<?php

declare(strict_types=1);

namespace Docs\Hooks;

// #region resources/lifecycle-hooks/3
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;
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

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required()->maxLength(20),
            Select::relationship($order->customer->name)->searchable()->required(),
            TextInput::make($order->total)->required()->minValue(0),
            TextInput::make($order->shipping_country)->required()->maxLength(100),
            DateTimePicker::make($order->placed_at)->required(),
            ToggleButtons::enum($order->status),
            DateTimePicker::make($order->shipped_at),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }

    #[\Override]
    public function mutateBeforeCreate(array $attributes): array
    {
        return $this->stampShipment($attributes);
    }

    #[\Override]
    public function mutateBeforeSave(Model $order, array $attributes): array
    {
        return $this->stampShipment($attributes);
    }

    /**
     * @param  array<string, mixed>  $attributes
     * @return array<string, mixed>
     */
    private function stampShipment(array $attributes): array
    {
        $isShipped = ($attributes['status'] ?? null) === OrderStatus::Shipped->value;
        if ($isShipped && array_key_exists('shipped_at', $attributes)) {
            $attributes['shipped_at'] ??= now();
        }

        return $attributes;
    }
}
// #endregion resources/lifecycle-hooks/3
