<?php

declare(strict_types=1);

use App\Enums\ProductStatus;
use App\Models\Product;
use Docs\Pages\Drafts\ProductResource;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\SaveButton;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Form\ToggleButtons;
use Halogen\Schema\Operation;

use function Halogen\Form\field;

$product = new Columns(Product::class);

// #region resources/drafts-and-publishing/several
$featured = Form::make([
    TextInput::make($product->name)->required()->maxLength(255),
    ToggleButtons::enum($product->status)->grouped(),
    Toggle::make($product->featured),
])->saveButtons([
    SaveButton::make('publish')->set($product->status, ProductStatus::Active),
    SaveButton::make('feature')
        ->label('Publish on the home page')
        ->set($product->status, ProductStatus::Active)
        ->set($product->featured, true),
]);
// #endregion resources/drafts-and-publishing/several

// #region resources/drafts-and-publishing/conditions
$sold = Form::make([
    TextInput::make($product->name)->required()->maxLength(255),
    ToggleButtons::enum($product->status)->grouped(),
])->saveButtons([
    SaveButton::make('publish')
        ->set($product->status, ProductStatus::Active)
        ->visibleWhen(field($product->status)->eq(ProductStatus::Draft)),
    SaveButton::make('take-off-sale')
        ->set($product->status, ProductStatus::Archived)
        ->hiddenWhen(field($product->status)->eq(ProductStatus::Draft))
        ->hiddenOn(Operation::Create),
]);
// #endregion resources/drafts-and-publishing/conditions

// #region resources/drafts-and-publishing/access
$reviewed = Form::make([
    TextInput::make($product->name)->required()->maxLength(255),
    ToggleButtons::enum($product->status)->grouped()->editableFor('publish'),
])->saveButtons([
    SaveButton::make('publish')->set($product->status, ProductStatus::Active),
]);
// #endregion resources/drafts-and-publishing/access

// #region resources/drafts-and-publishing/button-access
$shortcut = Form::make([
    TextInput::make($product->name)->required()->maxLength(255),
    ToggleButtons::enum($product->status)->grouped(),
])->saveButtons([
    SaveButton::make('publish')
        ->set($product->status, ProductStatus::Active)
        ->visibleFor('publish'),
]);
// #endregion resources/drafts-and-publishing/button-access

return [
    'resources/drafts-and-publishing/publish' => (new ProductResource)->form($product),
    'resources/drafts-and-publishing/several' => $featured,
    'resources/drafts-and-publishing/conditions' => $sold,
    'resources/drafts-and-publishing/access' => $reviewed,
    'resources/drafts-and-publishing/button-access' => $shortcut,
];
