<?php

declare(strict_types=1);

use App\Models\Product;
use Docs\HowItWorks\Form\ProductResource;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;

$product = new Columns(Product::class);

return [
    'getting-started/how-it-works/schema-and-renderers-1' => (new ProductResource)->form($product),
    'getting-started/how-it-works/type-safety-1' => Form::make([
        // #region getting-started/how-it-works/type-safety-1
        TextInput::make($product->sku)->required()->maxLength(32),
        TextInput::make($product->stock)->required()->minValue(0)->suffix('units'),
        Toggle::make($product->featured),
        // #endregion getting-started/how-it-works/type-safety-1
    ]),
];
