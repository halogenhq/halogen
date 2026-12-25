<?php

declare(strict_types=1);

namespace Docs\HowItWorks\Form;

// #region getting-started/how-it-works/schema-and-renderers-1
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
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

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->sku)->label('SKU')->required()->maxLength(32),
            Select::relationship($product->category->name)->label('Category')->searchable()->required(),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name),
        ]);
    }
}
// #endregion getting-started/how-it-works/schema-and-renderers-1
