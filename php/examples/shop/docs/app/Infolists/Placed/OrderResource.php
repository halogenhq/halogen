<?php

declare(strict_types=1);

namespace Docs\Infolists\Placed;

use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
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

    // #region infolists/entry-basics/21
    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->prefix('#')->required(),
            TextEntry::make($order->placed_at)
                ->label('Placed')
                ->dateTime()
                ->hiddenOn(Operation::Create),
        ]);
    }
    // #endregion infolists/entry-basics/21

    public function table(Columns $order): Table
    {
        return Table::make([TextColumn::make($order->number)]);
    }
}
