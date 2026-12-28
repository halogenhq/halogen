<?php

declare(strict_types=1);

namespace Docs\Relations\Added;

use App\Models\Customer;
use App\Models\OrderItem;
use Halogen\Action\CreateAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/** @extends RelationManager<Customer, OrderItem> */
class CustomerItems extends RelationManager
{
    public function relationship(Columns $customer): Relation
    {
        return $customer->items;
    }

    public function table(Columns $item): Table
    {
        return Table::make([
            TextColumn::relationship($item->product->name)->label('Product'),
            TextColumn::make($item->quantity)->numeric(0),
        ])->recordActions([ViewAction::make()])->toolbarActions([]);
    }

    // #region resources/managing-relationships/create-through
    public function form(Columns $item): Form
    {
        return Form::make([
            Select::relationship($item->order->number)->required(),
            Select::relationship($item->product->name)->required(),
            TextInput::make($item->quantity)->required()->minValue(1),
            TextInput::make($item->unit_price)->required(),
        ]);
    }

    public function headerActions(Columns $item): array
    {
        return [CreateAction::make()];
    }

    #[\Override]
    public function createRecord(Model $item, array $inputs): OrderItem
    {
        $item->saveOrFail();

        return $item;
    }
    // #endregion resources/managing-relationships/create-through
}
