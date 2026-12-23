<?php

namespace Docs\Quickstart;

use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
class ProductResource extends Resource
{
    protected string $model = Product::class;

    // #region getting-started/quickstart/form
    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
            TextInput::make($product->sku)->label('SKU')->required()->maxLength(32)->unique(),
            TextInput::make($product->price)->prefix('$')->required()->minValue(0),
            TextInput::make($product->stock)->required()->minValue(0)->suffix('units'),
        ]);
    }
    // #endregion getting-started/quickstart/form

    // #region getting-started/quickstart/table
    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->description($product->sku)->sortable()->searchable(),
            TextColumn::make($product->price)->money('USD')->sortable(),
            TextColumn::make($product->stock)->numeric(0)->sortable(),
        ]);
    }
    // #endregion getting-started/quickstart/table

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }
}
