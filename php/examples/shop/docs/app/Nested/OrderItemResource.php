<?php

declare(strict_types=1);

namespace Docs\Nested;

// #region resources/relation-managers/nested-resources-1
use App\Models\OrderItem;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<OrderItem> */
class OrderItemResource extends Resource
{
    protected string $model = OrderItem::class;

    public function parentRelationship(Columns $item): Relation
    {
        return $item->order;
    }

    public function navigationLabel(): string
    {
        return 'Items';
    }

    public function form(Columns $item): Form
    {
        return Form::make([
            Select::relationship($item->product->name)->label('Product')->searchable()->required(),
            TextInput::make($item->quantity)->required()->minValue(1),
            TextInput::make($item->unit_price)->prefix('$')->required()->minValue(0),
        ]);
    }

    public function table(Columns $item): Table
    {
        return Table::make([
            TextColumn::relationship($item->product->name)->label('Product'),
            TextColumn::make($item->quantity)->numeric(0),
            TextColumn::make($item->unit_price)->label('Each')->money('USD'),
        ]);
    }
}
// #endregion resources/relation-managers/nested-resources-1
