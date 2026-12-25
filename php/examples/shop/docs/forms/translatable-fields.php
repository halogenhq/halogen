<?php

declare(strict_types=1);

use App\Models\Product;
use Docs\Forms\TranslatableFields\ProductResource;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;

use function Halogen\Form\field;

$product = new Columns(Product::class);

return [
    'forms/translatable-fields/field' => (new ProductResource)->form($product),
    'forms/translatable-fields/required-locales' => Form::make([
        // #region forms/translatable-fields/required-locales
        TextInput::make($product->summary)->translatable()->requiredLocales('en', 'vi'),
        // #endregion forms/translatable-fields/required-locales
    ]),
    'forms/translatable-fields/expression' => Form::make([
        // #region forms/translatable-fields/expression
        TextInput::make($product->summary)->translatable(),
        Toggle::make($product->featured)->visibleWhen(field($product->summary)->filled()),
        // #endregion forms/translatable-fields/expression
    ]),
];
