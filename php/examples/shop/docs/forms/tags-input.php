<?php

declare(strict_types=1);

use App\Models\Customer;
use App\Models\Product;
use App\Models\Tag;
use Docs\Forms\TagsInput\CustomerResource;
use Docs\Forms\TagsInput\TagNames;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TagsInput;
use Halogen\Schema\Color;
use Halogen\Schema\SplitKey;

$customer = new Columns(Customer::class);
$product = new Columns(Product::class);

return [
    'forms/tags-input/1' => (new CustomerResource)->form($customer),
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
    'forms/tags-input/without-new-tags' => Form::make([
        // #region forms/tags-input/without-new-tags
        TagsInput::make($customer->tags)->suggestions('wholesale', 'vip', 'press')->withoutNewTags(),
        // #endregion forms/tags-input/without-new-tags
    ]),
    'forms/tags-input/new-tags-for' => Form::make([
        // #region forms/tags-input/new-tags-for
        TagsInput::make($customer->tags)->suggestions('wholesale', 'vip', 'press')->newTagsFor('create', Tag::class),
        // #endregion forms/tags-input/new-tags-for
    ]),
    'forms/tags-input/empty-message' => Form::make([
        // #region forms/tags-input/empty-message
        TagsInput::make($customer->tags)
            ->suggestions('wholesale', 'vip', 'press')
            ->withoutNewTags()
            ->emptyMessage('No such tag. Ask an admin to add it.'),
        // #endregion forms/tags-input/empty-message
    ]),
    'forms/tags-input/related' => Form::make([
        // #region forms/tags-input/related
        TagsInput::related($product->input('tag_names'), new TagNames),
        // #endregion forms/tags-input/related
    ]),
    'forms/tags-input/search-debounce' => Form::make([
        // #region forms/tags-input/search-debounce
        TagsInput::related($product->input('tag_names'), new TagNames)->searchDebounce(500),
        // #endregion forms/tags-input/search-debounce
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
        TagsInput::make($customer->tags)->reorderable()->withoutReorderingButtons(),
        // #endregion forms/tags-input/10
    ]),
];
