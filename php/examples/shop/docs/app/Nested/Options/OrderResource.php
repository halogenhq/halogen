<?php

declare(strict_types=1);

namespace Docs\Nested\Options;

use App\Models\Order;
use Docs\Nested\OrderItemResource;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\ResourceRelationManager;
use Halogen\Schema\Operation;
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
            TextInput::make($order->number)->required()->maxLength(20),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }

    // #region resources/nested-resources/manager-options
    public function relationManagers(): array
    {
        return [
            ResourceRelationManager::make(OrderItemResource::class)->eager()->hiddenOn(Operation::Edit),
        ];
    }
    // #endregion resources/nested-resources/manager-options
}
