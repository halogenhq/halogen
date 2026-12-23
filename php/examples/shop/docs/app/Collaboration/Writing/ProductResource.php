<?php

declare(strict_types=1);

namespace Docs\Collaboration\Writing;

// #region panels/collaboration/3
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\RichEditor;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

use function Halogen\Form\field;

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
            TextInput::make($product->name)->required()->maxLength(255),
            ToggleButtons::enum($product->status)->required(),
            RichEditor::make($product->description)
                ->nullable()
                ->collaborative()
                ->disabledWhen(field($product->status)->eq(ProductStatus::Archived))
                ->columnSpanFull(),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
        ]);
    }
}
// #endregion panels/collaboration/3
