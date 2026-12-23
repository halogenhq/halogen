<?php

declare(strict_types=1);

namespace Docs\Pages\Locked;

// #region resources/pages/edit-page-6
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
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
            TextInput::make($order->shipping_country)->required()->maxLength(100),
            Textarea::make($order->notes)->nullable()->rows(3),
        ]);
    }

    public function formLocked(Model $order): ?string
    {
        return match ($order->status) {
            OrderStatus::Delivered => "This order was delivered, so it can't change.",
            OrderStatus::Cancelled => "This order was cancelled, so it can't change.",
            default => null,
        };
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }
}
// #endregion resources/pages/edit-page-6
