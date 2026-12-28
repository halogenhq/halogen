<?php

declare(strict_types=1);

use App\Enums\ProductStatus;
use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Docs\Forms\Fields\ProductResource;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Grid;
use Halogen\Form\Markdown;
use Halogen\Form\Section;
use Halogen\Form\Select;
use Halogen\Form\Slot;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;

use function Halogen\Form\field;

$product = new Columns(Product::class);
$order = new Columns(Order::class);
$customer = new Columns(Customer::class);
$category = new Columns(Category::class);

return [
    'forms/field-basics/1' => (new ProductResource)->form($product),
    'forms/field-basics/2' => Form::make([
        // #region forms/field-basics/2
        TextInput::make($order->number)->label('Order number'),
        // #endregion forms/field-basics/2
    ]),
    'forms/field-basics/4' => Form::make([
        // #region forms/field-basics/4
        TextInput::make($customer->phone)->tel()->nullable()->inlineLabel(),
        // #endregion forms/field-basics/4
    ]),
    'forms/field-basics/5' => Form::make([
        // #region forms/field-basics/5
        TextInput::make($customer->phone)->tel()->nullable()->placeholder('+1 555 0100'),
        // #endregion forms/field-basics/5
    ]),
    'forms/field-basics/6' => Form::make([
        // #region forms/field-basics/6
        TextInput::make($product->stock)->helperText('Reordered below 10 units.')->required(),
        // #endregion forms/field-basics/6
    ]),
    'forms/field-basics/7' => Form::make([
        // #region forms/field-basics/7
        TextInput::make($order->shipping_country)->hint('Where the parcel goes'),
        // #endregion forms/field-basics/7
    ]),
    'forms/field-basics/8' => Form::make([
        // #region forms/field-basics/8
        TextInput::make($order->number)->hint('Set by the store')->hintIcon(Icon::Lock),
        // #endregion forms/field-basics/8
    ]),
    'forms/field-basics/9' => Form::make([
        // #region forms/field-basics/9
        TextInput::make($product->price)->hint('Includes tax')->hintColor(Color::Warning)->required(),
        // #endregion forms/field-basics/9
    ]),
    'forms/field-basics/10' => Form::make([
        // #region forms/field-basics/10
        TextInput::make($order->number)
            ->hintIcon(Icon::Lock)
            ->hintIconTooltip('The store numbers orders as customers place them.'),
        // #endregion forms/field-basics/10
    ]),
    'forms/field-basics/11' => Form::make([
        // #region forms/field-basics/11
        TextInput::make($product->name)->afterLabel(Slot::text('Public')->prefixIcon(Icon::Globe)->color(Color::Gray)),
        // #endregion forms/field-basics/11
    ]),
    'forms/field-basics/12' => Form::make([
        // #region forms/field-basics/12
        TextInput::make($product->sku)->maxLength(32)->belowContent(Slot::characterCount()),
        // #endregion forms/field-basics/12
    ]),
    'forms/field-basics/13' => Form::make([
        // #region forms/field-basics/13
        TextInput::make($customer->name)->required(),
        // #endregion forms/field-basics/13
    ]),
    'forms/field-basics/14' => Form::make([
        // #region forms/field-basics/14
        TextInput::make($order->number)->requiredOn(Operation::Create)->disabledOn(Operation::Edit),
        // #endregion forms/field-basics/14
    ]),
    'forms/field-basics/15' => Form::make([
        // #region forms/field-basics/15
        TextInput::make($category->name)->required()->withoutRequiredMark(),
        // #endregion forms/field-basics/15
    ]),
    'forms/fields/live-validation' => Form::make([
        // #region forms/fields/live-validation
        TextInput::make($customer->email)->email()->required()->unique()->liveValidation(),
        TextInput::make($customer->phone)->tel()->nullable()->withoutLiveValidation(),
        // #endregion forms/fields/live-validation
    ]),
    'forms/field-basics/17' => Form::make([
        // #region forms/field-basics/17
        Select::enum($product->status)->default(ProductStatus::Draft),
        // #endregion forms/field-basics/17
    ]),
    'forms/field-basics/18' => Form::make([
        // #region forms/field-basics/18
        DateTimePicker::make($order->placed_at)->defaultUsing(fn () => now()),
        // #endregion forms/field-basics/18
    ]),
    'forms/fields/default-query' => Form::make([
        // #region forms/fields/default-query
        TextInput::make($category->position)->defaultUsing(fn (): int => Category::query()->count() + 1),
        // #endregion forms/fields/default-query
    ]),
    'forms/field-basics/19' => Form::make([
        // #region forms/field-basics/19
        DateTimePicker::make($order->shipped_at)->hiddenOn(Operation::Create),
        // #endregion forms/field-basics/19
    ]),
    'forms/field-basics/20' => Form::make([
        // #region forms/field-basics/20
        TextInput::make($order->number)->required()->visibleOn(Operation::Create, Operation::View),
        // #endregion forms/field-basics/20
    ]),
    'forms/fields/gifts' => Form::make([
        // #region forms/fields/gifts
        Toggle::make($order->gift_wrap),
        Textarea::make($order->notes)
            ->nullable()
            ->label('Gift message')
            ->hiddenWhen(field($order->gift_wrap)->eq(false))
            ->requiredWhen(field($order->gift_wrap)->isTrue()),
        // #endregion forms/fields/gifts
    ]),
    'forms/field-basics/21' => Form::make([
        // #region forms/field-basics/21
        TextInput::make($product->sku)->disabled(),
        // #endregion forms/field-basics/21
    ]),
    'forms/field-basics/22' => Form::make([
        // #region forms/field-basics/22
        Select::relationship($order->customer->name)->label('Customer')->required()->disabledOn(Operation::Edit),
        // #endregion forms/field-basics/22
    ]),
    'forms/field-basics/23' => Form::make([
        // #region forms/field-basics/23
        TextInput::make($order->total)->prefix('$')->readOnly(),
        // #endregion forms/field-basics/23
    ]),
    'forms/fields/access' => Form::make([
        // #region forms/fields/access
        TextInput::make($product->cost)->nullable()->visibleFor('viewCost'),
        TextInput::make($product->price)->editableFor('viewCost')->required(),
        // #endregion forms/fields/access
    ]),
    'forms/field-basics/24' => Form::make([
        // #region forms/field-basics/24
        TextInput::make($product->name)->required()->autofocus(),
        // #endregion forms/field-basics/24
    ]),
    'forms/field-basics/25' => Form::make([
        // #region forms/field-basics/25
        TextInput::make($order->number)->columnSpan(1),
        TextInput::make($order->total)->prefix('$')->required()->columnSpan(1),
        Textarea::make($order->notes)->nullable()->rows(3)->columnSpan(2),
        // #endregion forms/field-basics/25
    ]),
    'forms/field-basics/26' => Form::make([
        // #region forms/field-basics/26
        TextInput::make($order->number)->columnSpan(1),
        TextInput::make($order->shipping_country)->columnSpan(1),
        Textarea::make($order->notes)->nullable()->rows(3)->columnSpanFull(),
        // #endregion forms/field-basics/26
    ]),
    'forms/field-basics/27' => Form::make([
        // #region forms/field-basics/27
        TextInput::make($order->number),
        TextInput::make($order->total)->prefix('$')->required()->columnSpan(1)->columnStart(2),
        // #endregion forms/field-basics/27
    ]),
    'forms/field-basics/28' => Form::make([
        // #region forms/field-basics/28
        TextInput::make($order->number)->columnSpan(1),
        TextInput::make($order->total)->prefix('$')->required()->columnSpan(1)->columnOrder(-1),
        TextInput::make($order->shipping_country)->columnSpan(1),
        // #endregion forms/field-basics/28
    ]),
    'forms/field-basics/extra-inputs-2' => Form::make([
        // #region forms/field-basics/extra-inputs-2
        TextInput::make($customer->name)->required()->maxLength(255),
        TextInput::make($customer->email)->email()->required()->unique()->confirmed(),
        TextInput::make($customer->input('email_confirmation'))->label('Confirm email')->email()->required(),
        TextInput::make($customer->country)->required()->maxLength(100),
        // #endregion forms/field-basics/extra-inputs-2
    ]),
    'forms/field-basics/3' => Form::make([
        // #region forms/field-basics/3
        Section::make('Product name')->schema([
            TextInput::make($product->name)->hiddenLabel(),
        ]),
        // #endregion forms/field-basics/3
    ]),
    'forms/fields/guidance' => Form::make([
        // #region forms/fields/guidance
        TextInput::make($product->sku)
            ->label('SKU')
            ->afterLabel(Slot::icon(Icon::Store))
            ->hint('Warehouse')
            ->helperText(Markdown::make('Use the code on the **shelf label**.')),
        // #endregion forms/fields/guidance
    ]),
    'forms/layout/grid-and-flex-2' => Form::make([
        // #region forms/layout/grid-and-flex-2
        Grid::make()->columns(3)->schema([
            TextInput::make($product->name)->columnSpan(['default' => 1, '2xl' => 2]),
            TextInput::make($product->sku),
        ]),
        // #endregion forms/layout/grid-and-flex-2
    ]),
];
