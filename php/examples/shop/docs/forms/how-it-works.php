<?php

declare(strict_types=1);

use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;

$product = new Columns(Product::class);

return [
    'getting-started/how-it-works/schema-and-renderers-1' => Form::make([
        // #region getting-started/how-it-works/schema-and-renderers-1
        TextInput::make($product->sku)->label('SKU')->required()->maxLength(32),
        Select::relationship($product->category->name)->label('Category')->searchable()->required(),
        // #endregion getting-started/how-it-works/schema-and-renderers-1
    ]),
    'getting-started/how-it-works/type-safety-1' => Form::make([
        // #region getting-started/how-it-works/type-safety-1
        TextInput::make($product->sku)->required()->maxLength(32),
        TextInput::make($product->stock)->required()->minValue(0)->suffix('units'),
        Toggle::make($product->featured),
        // #endregion getting-started/how-it-works/type-safety-1
    ]),
];
