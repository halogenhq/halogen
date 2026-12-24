<?php

declare(strict_types=1);

namespace Docs\RelatedValues;

use App\Admin\Plugins\ReorderPoints;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ReorderedProductResource extends Resource
{
    protected string $model = Product::class;

    public function form(Columns $product): Form
    {
        return Form::make([TextInput::make($product->name)->required()]);
    }

    // #region extending/custom-components/related-columns
    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name),
            TextColumn::loaded('reorder_below', (new ReorderPoints)->load(...))
                ->label('Reorder below')
                ->placeholder('Default')
                ->visibleFor('create'),
        ]);
    }

    public function infolist(Columns $product): Infolist
    {
        return Infolist::make([
            TextEntry::make($product->name),
            TextEntry::loaded('reorder_below', (new ReorderPoints)->load(...))
                ->label('Reorder below')
                ->placeholder('Default')
                ->visibleFor('create'),
        ]);
    }
    // #endregion extending/custom-components/related-columns
}
