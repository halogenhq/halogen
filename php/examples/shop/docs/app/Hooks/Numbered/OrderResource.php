<?php

declare(strict_types=1);

namespace Docs\Hooks\Numbered;

// #region resources/lifecycle-hooks/replacing-writes-1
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
            Select::relationship($order->customer->name)->required(),
            TextInput::make($order->total)->prefix('$')->required()->minValue(0),
            TextInput::make($order->shipping_country)->required()->maxLength(100),
            DateTimePicker::make($order->placed_at)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }

    /** An order entered by the team takes the next number, as the store's own orders do. */
    #[\Override]
    public function createRecord(Model $order): Model
    {
        $last = Order::query()->latest('id')->first();
        $order->number = (string) ((int) ($last->number ?? 10_000) + 1);
        $order->saveOrFail();

        return $order;
    }
}
// #endregion resources/lifecycle-hooks/replacing-writes-1
