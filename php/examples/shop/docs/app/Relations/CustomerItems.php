<?php

declare(strict_types=1);

namespace Docs\Relations;

// #region resources/relation-managers/customer-items
use App\Models\Customer;
use App\Models\OrderItem;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Customer, OrderItem> */
class CustomerItems extends RelationManager
{
    public function relationship(Columns $customer): Relation
    {
        return $customer->items;
    }

    public function form(Columns $item): Form
    {
        return Form::make([
            TextInput::make($item->quantity)->required()->minValue(1),
        ]);
    }

    public function table(Columns $item): Table
    {
        return Table::make([
            TextColumn::relationship($item->product->name)->label('Product')->searchable(),
            TextColumn::relationship($item->order->number)->label('Order')->prefix('#'),
            TextColumn::make($item->quantity)->numeric(0),
            TextColumn::make($item->unit_price)->money('USD'),
        ])->recordActions([ViewAction::make()])->toolbarActions([]);
    }
}
// #endregion resources/relation-managers/customer-items
