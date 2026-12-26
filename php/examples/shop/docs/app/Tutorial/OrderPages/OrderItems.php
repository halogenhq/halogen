<?php

declare(strict_types=1);

namespace Docs\Tutorial\OrderPages;

use App\Models\Order;
use App\Models\OrderItem;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\DB;

/** @extends RelationManager<Order, OrderItem> */
final class OrderItems extends RelationManager
{
    public function relationship(Columns $order): Relation
    {
        return $order->items;
    }

    public function form(Columns $item): Form
    {
        return Form::make([
            Select::relationship($item->product->name)->required(),
            TextInput::make($item->quantity)->required(),
            TextInput::make($item->unit_price)->required(),
        ]);
    }

    public function table(Columns $item): Table
    {
        return Table::make([
            TextColumn::make($item->quantity),
        ]);
    }

    // #region getting-started/tutorial-orders/view-page-8
    public static function updateTotal(OrderItem $item): void
    {
        $total = OrderItem::query()
            ->where('order_id', $item->order_id)
            ->sum(DB::raw('quantity * unit_price'));

        $item->order()->update(['total' => $total]);
    }
    // #endregion getting-started/tutorial-orders/view-page-8

    // #region getting-started/tutorial-orders/view-page-9
    #[\Override]
    public function afterCreate(Model $item): void
    {
        self::updateTotal($item);
    }

    #[\Override]
    public function afterSave(Model $item): void
    {
        self::updateTotal($item);
    }

    #[\Override]
    public function afterDelete(Model $item): void
    {
        self::updateTotal($item);
    }
    // #endregion getting-started/tutorial-orders/view-page-9
}
