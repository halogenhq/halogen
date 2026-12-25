<?php

declare(strict_types=1);

use App\Models\Customer;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TagsInput;
use Halogen\Schema\Color;
use Halogen\Schema\SplitKey;

$customer = new Columns(Customer::class);
$product = new Columns(Product::class);

return [
    'forms/tags-input/1' => Form::make([
        // #region forms/tags-input/1
        TagsInput::make($customer->tags),
        // #endregion forms/tags-input/1
    ]),
    'forms/tags-input/3' => Form::make([
        // #region forms/tags-input/3
        TagsInput::separated($product->keywords, ',')
            ->nullable()
            ->helperText('Words shoppers search for, such as "earbuds".'),
        // #endregion forms/tags-input/3
    ]),
    'forms/tags-input/suggestions' => Form::make([
        // #region forms/tags-input/suggestions
        TagsInput::make($customer->tags)->suggestions('wholesale', 'vip', 'press'),
        // #endregion forms/tags-input/suggestions
    ]),
    'forms/tags-input/default' => Form::make([
        // #region forms/tags-input/default
        TagsInput::make($customer->tags)->default('wholesale'),
        // #endregion forms/tags-input/default
    ]),
    'forms/tags-input/4' => Form::make([
        // #region forms/tags-input/4
        TagsInput::make($customer->tags)->splitKeys(SplitKey::Comma, SplitKey::Space),
        // #endregion forms/tags-input/4
    ]),
    'forms/tags-input/5' => Form::make([
        // #region forms/tags-input/5
        TagsInput::make($customer->tags)->tagPrefix('#'),
        // #endregion forms/tags-input/5
    ]),
    'forms/tags-input/6' => Form::make([
        // #region forms/tags-input/6
        TagsInput::make($customer->tags)->tagSuffix(' customer'),
        // #endregion forms/tags-input/6
    ]),
    'forms/tags-input/7' => Form::make([
        // #region forms/tags-input/7
        TagsInput::make($customer->tags)->color(Color::Info),
        // #endregion forms/tags-input/7
    ]),
    'forms/tags-input/limits' => Form::make([
        // #region forms/tags-input/limits
        TagsInput::make($customer->tags)->minItems(1)->maxItems(5),
        // #endregion forms/tags-input/limits
    ]),
    'forms/tags-input/8' => Form::make([
        // #region forms/tags-input/8
        TagsInput::make($customer->tags)->tagRules(['alpha_dash', 'max:20']),
        // #endregion forms/tags-input/8
    ]),
    'forms/tags-input/processing' => Form::make([
        // #region forms/tags-input/processing
        TagsInput::make($customer->tags)->maxItemsForProcessing(1000),
        // #endregion forms/tags-input/processing
    ]),
    'forms/tags-input/11' => Form::make([
        // #region forms/tags-input/11
        TagsInput::make($customer->tags)->stripCharacters('#'),
        // #endregion forms/tags-input/11
    ]),
    'forms/tags-input/9' => Form::make([
        // #region forms/tags-input/9
        TagsInput::make($customer->tags)->reorderable(),
        // #endregion forms/tags-input/9
    ]),
    'forms/tags-input/10' => Form::make([
        // #region forms/tags-input/10
        TagsInput::make($customer->tags)->reorderableWithButtons(),
        // #endregion forms/tags-input/10
    ]),
];
