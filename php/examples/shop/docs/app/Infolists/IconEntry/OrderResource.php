<?php

declare(strict_types=1);

namespace Docs\Infolists\IconEntry;

// #region infolists/icon-entry/8
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\IconEntry;
use Halogen\Entries\Infolist;
use Halogen\Form\Form;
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
        ]);
    }

    public function infolist(Columns $order): Infolist
    {
        return Infolist::make([
            IconEntry::make($order->status)
                ->icons(OrderStatus::icons())
                ->colors(OrderStatus::colors())
                ->labels(OrderStatus::labels()),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number),
        ]);
    }
}
// #endregion infolists/icon-entry/8
