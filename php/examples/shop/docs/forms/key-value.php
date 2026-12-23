<?php

declare(strict_types=1);

use App\Models\Product;
use Docs\Models\Setting;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\KeyValue;

$product = new Columns(Product::class);
$setting = new Columns(Setting::class);

return [
    'forms/tags-input/key-value-1' => Form::make([
        // #region forms/tags-input/key-value-1
        KeyValue::make($product->specifications),
        // #endregion forms/tags-input/key-value-1
    ]),
    'forms/tags-input/key-value-labels' => Form::make([
        // #region forms/tags-input/key-value-labels
        KeyValue::make($product->specifications)
            ->keyLabel('Specification')
            ->valueLabel('Detail')
            ->keyPlaceholder('Weight')
            ->valuePlaceholder('250 g'),
        // #endregion forms/tags-input/key-value-labels
    ]),
    'forms/tags-input/key-value-3' => Form::make([
        // #region forms/tags-input/key-value-3
        KeyValue::make($product->specifications)->withoutAdding()->withoutDeleting()->withoutEditingKeys(),
        // #endregion forms/tags-input/key-value-3
    ]),
    'forms/tags-input/key-value-fixed-values' => Form::make([
        // #region forms/tags-input/key-value-fixed-values
        KeyValue::make($product->specifications)->withoutEditingValues(),
        // #endregion forms/tags-input/key-value-fixed-values
    ]),
    'forms/tags-input/key-value-support-hours' => Form::make([
        // #region forms/tags-input/key-value-support-hours
        KeyValue::make($setting->support_hours)->keyLabel('Days')->valueLabel('Hours')->reorderableWithButtons(),
        // #endregion forms/tags-input/key-value-support-hours
    ]),
];
