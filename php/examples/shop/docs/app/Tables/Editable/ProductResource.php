<?php

declare(strict_types=1);

namespace Docs\Tables\Editable;

// #region tables/editable-cells/1
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Table\SelectColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;
use Halogen\Table\ToggleColumn;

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
            TextInput::make($product->stock)->required()->minValue(0)->suffix('units'),
            Select::enum($product->status)->required(),
            Toggle::make($product->featured),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
            TextInputColumn::make($product->stock)->suffix('units')->width('8rem'),
            SelectColumn::enum($product->status),
            ToggleColumn::make($product->featured)->onIcon(Icon::Star)->onColor(Color::Warning),
        ]);
    }
}
// #endregion tables/editable-cells/1
