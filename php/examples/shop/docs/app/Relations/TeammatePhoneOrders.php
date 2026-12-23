<?php

declare(strict_types=1);

namespace Docs\Relations;

// #region resources/managing-relationships/associate
use App\Models\Order;
use Docs\Models\Teammate;
use Halogen\Action\AssociateAction;
use Halogen\Action\DissociateAction;
use Halogen\Action\DissociateBulkAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Teammate, Order> */
final class TeammatePhoneOrders extends RelationManager
{
    public function relationship(Columns $teammate): Relation
    {
        return $teammate->phoneOrders;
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
            TextColumn::make($order->total)->money('USD'),
        ])->recordActions([DissociateAction::make()])->toolbarActions([DissociateBulkAction::make()]);
    }

    public function headerActions(Columns $order): array
    {
        return [AssociateAction::make()];
    }
}
// #endregion resources/managing-relationships/associate
