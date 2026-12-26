<?php

declare(strict_types=1);

namespace Docs\Tutorial\OrderPages;

use App\Models\OrderItem;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/** @extends \Halogen\Resource<OrderItem> */
final class OrderItemResource extends Resource
{
    public function hasNavigation(): bool
    {
        return false;
    }

    public function form(Columns $item): Form
    {
        return Form::make([
            // #region getting-started/tutorial-orders/view-page-10
            Select::relationship($item->order->number)
                ->label('Order')
                ->searchable()
                ->required()
                ->disabledOn(Operation::Edit),
            // #endregion getting-started/tutorial-orders/view-page-10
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

    #[\Override]
    public function afterCreate(Model $item): void
    {
        OrderItems::updateTotal($item);
    }

    #[\Override]
    public function afterSave(Model $item): void
    {
        OrderItems::updateTotal($item);
    }

    #[\Override]
    public function afterDelete(Model $item): void
    {
        OrderItems::updateTotal($item);
    }
}
