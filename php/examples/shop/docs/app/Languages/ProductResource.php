<?php

declare(strict_types=1);

namespace Docs\Languages;

use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    protected string $model = Product::class;

    public function form(Columns $product): Form
    {
        return Form::make([TextInput::make($product->name)->required()]);
    }

    // #region panels/languages/9
    public function table(Columns $product): Table
    {
        return Table::make([TextColumn::make($product->stock)->label('In stock')]);
    }
    // #endregion panels/languages/9
}
