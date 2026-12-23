<?php

declare(strict_types=1);

namespace Docs\Components;

use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Alignment;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    protected string $model = Product::class;

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    // #region extending/custom-components/5
    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
            StockStepper::make($product->stock, step: 10)->label('Stock')->required(),
        ]);
    }
    // #endregion extending/custom-components/5

    // #region extending/custom-components/9
    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
            StockLevel::column($product->stock)
                ->label('Stock')
                ->sortable()
                ->alignment(Alignment::End)
                ->description($product->sku)
                ->tooltip('Units on the shelf'),
        ]);
    }
    // #endregion extending/custom-components/9

    // #region extending/custom-components/10
    public function infolist(Columns $product): Infolist
    {
        return Infolist::make([
            TextEntry::make($product->name),
            StockLevel::entry($product->stock)->label('Stock'),
        ]);
    }
    // #endregion extending/custom-components/10
}
