<?php

declare(strict_types=1);

namespace App\Admin;

// #region getting-started/tutorial-orders/view-page-4
use App\Models\OrderItem;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<OrderItem> */
final class OrderItemResource extends Resource
{
    protected string $model = OrderItem::class;

    public function hasNavigation(): bool
    {
        return false;
    }

    public function form(Columns $item): Form
    {
        return Form::make([
            Select::relationship($item->order->number)->label('Order')->searchable()->required(),
            Select::relationship($item->product->name)->label('Product')->searchable()->required(),
            TextInput::make($item->quantity)->required()->minValue(1)->default(1),
            TextInput::make($item->unit_price)->prefix('$')->required()->minValue(0),
        ]);
    }

    public function table(Columns $item): Table
    {
        return Table::make([
            TextColumn::relationship($item->order->number)->label('Order')->prefix('#'),
            TextColumn::relationship($item->product->name)->label('Product'),
            TextColumn::make($item->quantity)->numeric(0),
            TextColumn::make($item->unit_price)->money('USD'),
        ]);
    }
}
// #endregion getting-started/tutorial-orders/view-page-4
