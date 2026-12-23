<?php

declare(strict_types=1);

namespace Docs\Repeaters;

use App\Models\Order;
use App\Models\OrderItem;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
use Halogen\Form\Form;
use Halogen\Form\Repeater;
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

    // #region forms/repeater/31
    public function form(Columns $order): Form
    {
        return Form::make([
            Repeater::hasMany($order->items, $this->itemFields(...))
                ->afterCreate(fn (OrderItem $item) => $item->product()->decrement('stock', $item->quantity))
                ->afterDelete(fn (OrderItem $item) => $item->product()->increment('stock', $item->quantity)),
        ]);
    }

    /**
     * @param  Columns<OrderItem>  $item
     * @return list<Field>
     */
    private function itemFields(Columns $item): array
    {
        return [
            Select::relationship($item->product->name)->label('Product')->required(),
            TextInput::make($item->quantity)->required()->minValue(1),
            TextInput::make($item->unit_price)->prefix('$')->required()->minValue(0),
        ];
    }
    // #endregion forms/repeater/31

    public function table(Columns $order): Table
    {
        return Table::make([TextColumn::make($order->number)]);
    }
}
