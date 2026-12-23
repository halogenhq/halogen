<?php

declare(strict_types=1);

namespace Docs\Pages\Packing;

// #region resources/pages/view-page-1
use App\Enums\OrderStatus;
use App\Models\Order;
use App\Models\OrderItem;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TextEntry;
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

    public function infolist(Columns $order): Infolist
    {
        return Infolist::make([
            TextEntry::relationship($order->customer->name)->label('Customer'),
            TextEntry::make($order->status)
                ->badge()
                ->labels(OrderStatus::labels())
                ->colors(OrderStatus::colors()),
            TextEntry::make($order->total)->money('USD'),
            TextEntry::make($order->placed_at)->label('Placed')->dateTime(),
            TextEntry::make($order->shipping_country)->label('Ships to'),
            TextEntry::make($order->shipped_at)->dateTime()->placeholder('Not shipped yet'),
            RepeatableEntry::relationship($order->items)
                ->label('Items')
                ->grid(2)
                ->schema(OrderItem::class, fn (Columns $item): array => [
                    TextEntry::make($item->quantity),
                    TextEntry::make($item->unit_price)->label('Each')->money('USD'),
                ])
                ->columnSpanFull(),
            TextEntry::make($order->notes)->placeholder('No notes')->columnSpanFull(),
        ])->columns(2);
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
}
// #endregion resources/pages/view-page-1
