<?php

declare(strict_types=1);

namespace Docs\Relations\Shipping;

// #region resources/relation-managers/7
use App\Admin\Actions\MarkAsShipped;
use App\Models\Customer;
use App\Models\Order;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Customer, Order> */
final class CustomerOrders extends RelationManager
{
    public function relationship(Columns $customer): Relation
    {
        return $customer->orders;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number),
        ])->recordActions([MarkAsShipped::class, EditAction::make(), DeleteAction::make()]);
    }
}
// #endregion resources/relation-managers/7
