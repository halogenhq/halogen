<?php

declare(strict_types=1);

namespace Docs\Pages\OneSection;

// #region resources/pages/edit-page-7
use App\Models\Product;
use Halogen\Action\SaveSectionAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\RichEditor;
use Halogen\Form\Section;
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
            Section::make('Details')->schema([
                TextInput::make($product->name)->required()->maxLength(255),
                RichEditor::make($product->description)->nullable(),
            ]),
            Section::make('Pricing & inventory')
                ->columns(2)
                ->footerActions([SaveSectionAction::make()])
                ->schema([
                    TextInput::make($product->price)->prefix('$')->required()->minValue(0),
                    TextInput::make($product->stock)->required()->minValue(0)->suffix('units'),
                ]),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
        ]);
    }
}
// #endregion resources/pages/edit-page-7
