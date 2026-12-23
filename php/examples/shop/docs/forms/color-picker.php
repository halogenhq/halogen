<?php

declare(strict_types=1);

use App\Models\Category;
use Halogen\Eloquent\Columns;
use Halogen\Form\ColorPicker;
use Halogen\Form\Form;
use Halogen\Schema\ColorFormat;

$category = new Columns(Category::class);

return [
    'forms/slider/color-picker-1' => Form::make([
        // #region forms/slider/color-picker-1
        ColorPicker::make($category->color)->nullable(),
        // #endregion forms/slider/color-picker-1
    ]),
    'forms/slider/color-picker-3' => Form::make([
        // #region forms/slider/color-picker-3
        ColorPicker::make($category->color)->nullable()->format(ColorFormat::Oklch),
        // #endregion forms/slider/color-picker-3
    ]),
    'forms/slider/color-picker-alpha' => Form::make([
        // #region forms/slider/color-picker-alpha
        ColorPicker::make($category->color)->nullable()->alpha(),
        // #endregion forms/slider/color-picker-alpha
    ]),
    'forms/slider/color-picker-4' => Form::make([
        // #region forms/slider/color-picker-4
        ColorPicker::make($category->color)->nullable()->swatches('#1d4ed8', '#16a34a', '#ea580c'),
        // #endregion forms/slider/color-picker-4
    ]),
    'forms/slider/color-picker-5' => Form::make([
        // #region forms/slider/color-picker-5
        ColorPicker::make($category->color)->nullable()->default('#1d4ed8'),
        // #endregion forms/slider/color-picker-5
    ]),
];
