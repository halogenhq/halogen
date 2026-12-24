<?php

declare(strict_types=1);

namespace App\Admin\RelationManagers;

// #region getting-started/tutorial-orders/view-page-5
use App\Models\Order;
use App\Models\OrderItem;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Order, OrderItem> */
final class OrderItems extends RelationManager
{
    public function relationship(Columns $order): Relation
    {
        return $order->items;
    }

    public function icon(): Icon
    {
        return Icon::Package;
    }

    public function form(Columns $item): Form
    {
        return Form::make([
            Select::relationship($item->product->name)->label('Product')->searchable()->required(),
            TextInput::make($item->quantity)->required()->minValue(1)->default(1),
            TextInput::make($item->unit_price)->prefix('$')->required()->minValue(0),
        ]);
    }

    public function table(Columns $item): Table
    {
        return Table::make([
            TextColumn::relationship($item->product->name)->label('Product'),
            TextColumn::make($item->quantity)->numeric(0),
            TextColumn::make($item->unit_price)->money('USD'),
        ]);
    }
}
// #endregion getting-started/tutorial-orders/view-page-5
