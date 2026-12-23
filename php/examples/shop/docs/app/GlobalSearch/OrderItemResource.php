<?php

declare(strict_types=1);

namespace Docs\GlobalSearch;

// #region resources/global-search/12
use App\Models\OrderItem;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;

/** @extends \Halogen\Resource<OrderItem> */
final class OrderItemResource extends Resource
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

    public function globalSearch(Columns $item): GlobalSearch
    {
        return GlobalSearch::make([$item->product->name])
            ->queryUsing(fn (Builder $query): Builder => $query->with(['product', 'order']))
            ->titleUsing(fn (OrderItem $item): string => $item->product->name ?? '')
            ->detailsUsing(fn (OrderItem $item): array => ['Order' => "#{$item->order?->number}"]);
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
            TextColumn::relationship($item->product->name)->label('Product'),
        ]);
    }
}
// #endregion resources/global-search/12
