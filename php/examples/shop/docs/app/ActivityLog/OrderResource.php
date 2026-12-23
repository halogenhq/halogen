<?php

declare(strict_types=1);

namespace Docs\ActivityLog;

use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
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

    // #region resources/activity-log/restorable
    public function version(Columns $order): Column
    {
        return $order->lock_version;
    }

    public function isRestorable(): bool
    {
        return true;
    }
    // #endregion resources/activity-log/restorable

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required()->maxLength(20),
            Textarea::make($order->notes)->nullable()->rows(3),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }
}
