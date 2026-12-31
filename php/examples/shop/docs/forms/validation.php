<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Enums\ProductStatus;
use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use App\Models\User;
use Docs\Forms\Validation\ProductResource;
use Halogen\Eloquent\Columns;
use Halogen\Form\ColorPicker;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\IconPicker;
use Halogen\Form\RuleKind;
use Halogen\Form\Select;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Schema\Derive;
use Illuminate\Database\Query\Builder;
use Illuminate\Support\Facades\Auth;

$order = new Columns(Order::class);
$customer = new Columns(Customer::class);
$product = new Columns(Product::class);
$category = new Columns(Category::class);

return [
    'forms/validation/1' => (new ProductResource)->form($product),
    'forms/validation/2' => Form::make([
        // #region forms/validation/2
        Select::enum($order->status),
        DateTimePicker::make($order->shipped_at)->requiredIf($order->status, OrderStatus::Shipped),
        // #endregion forms/validation/2
    ]),
    'forms/validation/required-unless' => Form::make([
        // #region forms/validation/required-unless
        Select::enum($product->status),
        TextInput::make($product->cost)
            ->nullable()
            ->prefix('$')
            ->requiredUnless($product->status, ProductStatus::Draft),
        // #endregion forms/validation/required-unless
    ]),
    'forms/validation/required-with' => Form::make([
        // #region forms/validation/required-with
        TextInput::make($product->sale_price)->nullable()->prefix('$'),
        DateTimePicker::make($product->sale_ends_at)->requiredWith($product->sale_price),
        // #endregion forms/validation/required-with
    ]),
    'forms/validation/required-without' => Form::make([
        // #region forms/validation/required-without
        Textarea::make($product->description)->nullable(),
        TextInput::make($product->keywords)->nullable()->requiredWithout($product->description),
        // #endregion forms/validation/required-without
    ]),
    'forms/validation/required-if-accepted' => Form::make([
        // #region forms/validation/required-if-accepted
        Toggle::make($order->gift_wrap),
        Textarea::make($order->notes)
            ->nullable()
            ->label('Gift message')
            ->requiredIfAccepted($order->gift_wrap),
        // #endregion forms/validation/required-if-accepted
    ]),
    'forms/validation/prohibited-if' => Form::make([
        // #region forms/validation/prohibited-if
        Select::enum($order->status),
        DateTimePicker::make($order->shipped_at)->prohibitedIf($order->status, OrderStatus::Pending),
        // #endregion forms/validation/prohibited-if
    ]),
    'forms/validation/prohibited-unless' => Form::make([
        // #region forms/validation/prohibited-unless
        Select::enum($product->status),
        TextInput::make($product->sale_price)
            ->nullable()
            ->prefix('$')
            ->prohibitedUnless($product->status, ProductStatus::Active),
        // #endregion forms/validation/prohibited-unless
    ]),
    'forms/validation/prohibits' => Form::make([
        // #region forms/validation/prohibits
        ColorPicker::make($category->color)->nullable()->prohibits($category->icon),
        IconPicker::make($category->icon)->nullable(),
        // #endregion forms/validation/prohibits
    ]),
    'forms/validation/different' => Form::make([
        // #region forms/validation/different
        TextInput::make($product->name),
        TextInput::make($product->keywords)->nullable()->different($product->name),
        // #endregion forms/validation/different
    ]),
    'forms/validation/lengths' => Form::make([
        // #region forms/validation/lengths
        TextInput::make($customer->name)->minLength(2)->maxLength(255),
        TextInput::make($customer->country)->length(2),
        // #endregion forms/validation/lengths
    ]),
    'forms/validation/characters' => Form::make([
        // #region forms/validation/characters
        TextInput::make($product->sku)->label('SKU')->alphaDash(),
        // #endregion forms/validation/characters
    ]),
    'forms/validation/pattern' => Form::make([
        // #region forms/validation/pattern
        TextInput::make($product->sku)->label('SKU')->regex('^[A-Z]{3}-\d{4}$'),
        // #endregion forms/validation/pattern
    ]),
    'forms/validation/slug' => Form::make([
        // #region forms/validation/slug
        TextInput::make($product->name)->required(),
        TextInput::make($product->slug)
            ->deriveFrom($product->name, Derive::Slug)
            ->required()
            ->regex('^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$')
            ->unique(),
        // #endregion forms/validation/slug
    ]),
    'forms/validation/affixes' => Form::make([
        // #region forms/validation/affixes
        TextInput::make($product->sku)
            ->label('SKU')
            ->startsWith('AUD-', 'OUT-')
            ->doesntEndWith('-TEST'),
        // #endregion forms/validation/affixes
    ]),
    'forms/validation/3' => Form::make([
        // #region forms/validation/3
        TextInput::make($category->slug)->required()->notOneOf('cart', 'checkout', 'search', 'admin'),
        // #endregion forms/validation/3
    ]),
    'forms/validation/unique' => Form::make([
        // #region forms/validation/unique
        TextInput::make($product->sku)->label('SKU')->required()->unique(),
        // #endregion forms/validation/unique
    ]),
    'forms/validation/4' => Form::make([
        // #region forms/validation/4
        TextInput::make($category->name)
            ->required()
            ->maxLength(255)
            ->uniqueWhere(fn (Builder $query) => $query->whereNull('parent_id'))
            ->validationMessage(RuleKind::Unique, 'A top-level category has this :attribute.'),
        // #endregion forms/validation/4
    ]),
    'forms/validation/unique-outside-trash' => Form::make([
        // #region forms/validation/unique-outside-trash
        TextInput::make($product->sku)
            ->label('SKU')
            ->required()
            ->uniqueWhere(fn (Builder $query) => $query->whereNull('deleted_at')),
        // #endregion forms/validation/unique-outside-trash
    ]),
    'forms/validation/unique-in' => Form::make([
        // #region forms/validation/unique-in
        TextInput::make($customer->email)->email()->uniqueIn(new Columns(User::class)->email),
        // #endregion forms/validation/unique-in
    ]),
    'forms/validation/unique-in-where' => Form::make([
        // #region forms/validation/unique-in-where
        TextInput::make($category->slug)->uniqueInWhere(
            new Columns(Product::class)->slug,
            fn (Builder $query) => $query->where('status', ProductStatus::Active),
        ),
        // #endregion forms/validation/unique-in-where
    ]),
    'forms/validation/exists-in' => Form::make([
        // #region forms/validation/exists-in
        TextInput::make($order->customer_id)
            ->label('Customer number')
            ->required()
            ->integer()
            ->existsIn(new Columns(Customer::class)->id),
        // #endregion forms/validation/exists-in
    ]),
    'forms/validation/exists-in-where' => Form::make([
        // #region forms/validation/exists-in-where
        TextInput::make($order->customer_id)
            ->label('Customer number')
            ->required()
            ->integer()
            ->existsInWhere(
                new Columns(Customer::class)->id,
                fn (Builder $query) => $query->where('country', 'United States'),
            ),
        // #endregion forms/validation/exists-in-where
    ]),
    'forms/validation/5' => Form::make([
        // #region forms/validation/5
        TextInput::make($product->sku)->rules(['uppercase']),
        // #endregion forms/validation/5
    ]),
    'forms/validation/6' => Form::make([
        // #region forms/validation/6
        Select::enum($order->status)->rules([function (string $attribute, mixed $value, Closure $fail): void {
            if ($value === OrderStatus::Cancelled->value && Auth::user()?->isAdmin() !== true) {
                $fail('Only an admin may cancel an order.');
            }
        }]),
        // #endregion forms/validation/6
    ]),
    'forms/validation/7' => Form::make([
        // #region forms/validation/7
        Select::enum($order->status),
        DateTimePicker::make($order->shipped_at)
            ->requiredIf($order->status, OrderStatus::Shipped)
            ->validationAttribute('ship date')
            ->validationMessage(RuleKind::Required, 'A shipped order needs its :attribute.'),
        // #endregion forms/validation/7
    ]),
    'forms/validation/length-message' => Form::make([
        // #region forms/validation/length-message
        TextInput::make($product->sku)
            ->maxLength(32)
            ->validationAttribute('stock code')
            ->validationMessage(RuleKind::Max, 'Keep the :attribute within :max characters.'),
        // #endregion forms/validation/length-message
    ]),
    'forms/validation/8' => Form::make([
        // #region forms/validation/8
        TextInput::make($product->sku)->label('SKU')->required()->unique()->liveValidation(),
        // #endregion forms/validation/8
    ]),
];
