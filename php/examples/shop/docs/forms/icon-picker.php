<?php

declare(strict_types=1);

use App\Models\Category;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\IconPicker;
use Halogen\Schema\Icon;

$category = new Columns(Category::class);

return [
    'forms/icon-picker/1' => Form::make([
        // #region forms/icon-picker/1
        IconPicker::make($category->icon)->nullable()->helperText("The shelf's icon in the store's menu."),
        // #endregion forms/icon-picker/1
    ]),
    'forms/icon-picker/only' => Form::make([
        // #region forms/icon-picker/only
        IconPicker::make($category->icon)->nullable()->only(Icon::Headphones, Icon::Speaker, Icon::Watch, Icon::Camera),
        // #endregion forms/icon-picker/only
    ]),
    'forms/icon-picker/default' => Form::make([
        // #region forms/icon-picker/default
        IconPicker::make($category->icon)->nullable()->default(Icon::Package),
        // #endregion forms/icon-picker/default
    ]),
];
