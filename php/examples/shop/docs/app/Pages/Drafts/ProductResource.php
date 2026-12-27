<?php

declare(strict_types=1);

namespace Docs\Pages\Drafts;

// #region resources/drafts-and-publishing/publish
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\SaveButton;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
            Textarea::make($product->description)
                ->nullable()
                ->requiredIf($product->status, ProductStatus::Active),
            ToggleButtons::enum($product->status)->default(ProductStatus::Draft)->grouped(),
        ])->saveButtons([
            SaveButton::make('publish')->set($product->status, ProductStatus::Active),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
            TextColumn::make($product->status)->badge(),
        ]);
    }
}
// #endregion resources/drafts-and-publishing/publish
