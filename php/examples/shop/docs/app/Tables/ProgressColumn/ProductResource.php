<?php

declare(strict_types=1);

namespace Docs\Tables\ProgressColumn;

// #region tables/icon-column/progress-column-1
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\ProgressColumn;
use Halogen\Table\Table;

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
            TextInput::make($product->name)->required(),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            ProgressColumn::make($product->stock)->maxValue(100)->sortable(),
        ]);
    }
}
// #endregion tables/icon-column/progress-column-1
