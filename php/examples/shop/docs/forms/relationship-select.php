<?php

declare(strict_types=1);

use App\Enums\ProductStatus;
use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Docs\Forms\RelationshipSelect\OrderResource;
use Docs\Models\Banner;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\MorphToSelect;
use Halogen\Form\MorphType;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\TreeSelect;
use Illuminate\Database\Eloquent\Builder;

$order = new Columns(Order::class);
$customer = new Columns(Customer::class);
$product = new Columns(Product::class);
$category = new Columns(Category::class);
$banner = new Columns(Banner::class);

return [
    'forms/relationship-select/1' => (new OrderResource)->form($order),
    'forms/relationship-select/default' => Form::make([
        // #region forms/relationship-select/default
        Select::relationship($product->category->name)->label('Category')->required()->default(1),
        // #endregion forms/relationship-select/default
    ]),
    'forms/relationship-select/4' => Form::make([
        // #region forms/relationship-select/4
        Select::belongsToMany($product->tags->name),
        // #endregion forms/relationship-select/4
    ]),
    'forms/relationship-select/max-items' => Form::make([
        // #region forms/relationship-select/max-items
        Select::belongsToMany($product->tags->name)->minItems(1)->maxItems(10),
        // #endregion forms/relationship-select/max-items
    ]),
    'forms/relationship-select/pivot-data' => Form::make([
        // #region forms/relationship-select/pivot-data
        Select::belongsToMany($product->tags->name)->preload()->pivotData(['curated' => true]),
        // #endregion forms/relationship-select/pivot-data
    ]),
    'forms/relationship-select/6' => Form::make([
        // #region forms/relationship-select/6
        Select::relationship($order->customer->name)
            ->required()
            ->queryUsing(fn (Builder $query) => $query->where('country', 'Canada')),
        // #endregion forms/relationship-select/6
    ]),
    'forms/relationship-select/11' => Form::make([
        // #region forms/relationship-select/11
        TreeSelect::relationship($category->parent->name, $category->parent->parent_id)
            ->label('Parent')
            ->nullable()
            ->ignoreRecord(),
        // #endregion forms/relationship-select/11
    ]),
    'forms/relationship-select/7' => Form::make([
        // #region forms/relationship-select/7
        Select::relationship($order->customer->name)
            ->required()
            ->searchableColumns($order->customer->name, $order->customer->email),
        // #endregion forms/relationship-select/7
    ]),
    'forms/relationship-select/8' => Form::make([
        // #region forms/relationship-select/8
        Select::relationship($order->customer->name)
            ->label('Customer')
            ->required()
            ->optionLabelUsing(fn (Customer $customer): string => "{$customer->name} ({$customer->email})"),
        // #endregion forms/relationship-select/8
    ]),
    'forms/relationship-select/9' => Form::make([
        // #region forms/relationship-select/9
        Select::relationship($order->customer->name)
            ->label('Customer')
            ->required()
            ->optionDescriptionUsing(fn (Customer $customer): string => $customer->email),
        // #endregion forms/relationship-select/9
    ]),
    'forms/relationship-select/10' => Form::make([
        // #region forms/relationship-select/10
        Select::relationship($product->category->name)
            ->label('Category')
            ->required()
            ->optionImageUsing(
                fn (Category $category): ?string => $category->image === null ? null : "/storage/{$category->image}",
            ),
        // #endregion forms/relationship-select/10
    ]),
    'forms/relationship-select/preload' => Form::make([
        // #region forms/relationship-select/preload
        Select::relationship($order->customer->name)->required()->preload(),
        // #endregion forms/relationship-select/preload
    ]),
    'forms/relationship-select/options-limit' => Form::make([
        // #region forms/relationship-select/options-limit
        Select::relationship($order->customer->name)->required()->optionsLimit(20),
        // #endregion forms/relationship-select/options-limit
    ]),
    'forms/relationship-select/12' => Form::make([
        // #region forms/relationship-select/12
        Select::belongsToMany($product->tags->name)->createOptionForm(),
        // #endregion forms/relationship-select/12
    ]),
    'forms/relationship-select/13' => Form::make([
        // #region forms/relationship-select/13
        Select::relationship($order->customer->name)
            ->required()
            ->createOptionFormUsing(fn (Columns $customer): Form => Form::make([
                TextInput::make($customer->name)->required()->maxLength(255),
                TextInput::make($customer->email)->email()->required()->unique(),
                TextInput::make($customer->country)->required()->maxLength(100),
            ])),
        // #endregion forms/relationship-select/13
    ]),
    'forms/relationship-select/14' => Form::make([
        // #region forms/relationship-select/14
        Select::relationship($order->customer->name)
            ->label('Customer')
            ->required()
            ->createOptionForm()
            ->editOptionForm(),
        // #endregion forms/relationship-select/14
    ]),
    'forms/relationship-select/15' => Form::make([
        // #region forms/relationship-select/15
        Select::relationship($order->customer->name)->label('Customer')->required()->tableSelect(),
        // #endregion forms/relationship-select/15
    ]),
    'forms/relationship-select/5' => Form::make([
        // #region forms/relationship-select/5
        TreeSelect::relationship($product->category->name, $product->category->parent_id)
            ->label('Category')
            ->required(),
        // #endregion forms/relationship-select/5
    ]),
    'forms/relationship-select/tree-selects-3' => Form::make([
        // #region forms/relationship-select/tree-selects-3
        TreeSelect::relationship($product->category->name, $product->category->parent_id)
            ->label('Category')
            ->required()
            ->expanded(),
        // #endregion forms/relationship-select/tree-selects-3
    ]),
    'forms/relationship-select/morph-to-select-banner-form' => Form::make([
        // #region forms/relationship-select/morph-to-select-banner-form
        MorphToSelect::make($banner->target, [
            MorphType::make(Product::class, fn (Columns $product) => $product->name),
            MorphType::make(Category::class, fn (Columns $category) => $category->name),
        ])->label('Opens')->required(),
        // #endregion forms/relationship-select/morph-to-select-banner-form
    ]),
    'forms/relationship-select/morph-to-select-notes' => Form::make([
        // #region forms/relationship-select/morph-to-select-notes
        MorphToSelect::make($banner->target, [
            MorphType::make(Product::class, fn (Columns $product) => $product->name),
            MorphType::make(Category::class, fn (Columns $category) => $category->name),
        ])
            ->label('Opens')
            ->hint('Home page')
            ->helperText('Customers land here when they click the banner.')
            ->required(),
        // #endregion forms/relationship-select/morph-to-select-notes
    ]),
    'forms/relationship-select/morph-to-select-active-products' => Form::make([MorphToSelect::make($banner->target, [
        // #region forms/relationship-select/morph-to-select-active-products
        MorphType::make(Product::class, fn (Columns $product) => $product->name)
            ->label('Catalog product')
            ->queryUsing(fn (Builder $query) => $query->where('status', ProductStatus::Active))
            ->searchableColumns(new Columns(Product::class)->name, new Columns(Product::class)->sku)
            ->optionDescriptionUsing(fn (Product $product): string => $product->sku),
        // #endregion forms/relationship-select/morph-to-select-active-products
    ])->required()]),
    'forms/relationship-select/morph-to-select-type-modals' => Form::make([MorphToSelect::make($banner->target, [
        // #region forms/relationship-select/morph-to-select-type-modals
        MorphType::make(Product::class, fn (Columns $product) => $product->name)->tableSelect(),
        MorphType::make(Category::class, fn (Columns $category) => $category->name)->createOptionForm()->editOptionForm(),
        // #endregion forms/relationship-select/morph-to-select-type-modals
    ])->required()]),
];
