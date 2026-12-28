<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Enums\ProductStatus;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Docs\Forms\ConditionalFields\Address;
use Docs\Forms\ConditionalFields\OrderResource;
use Docs\Models\Parcel;
use Halogen\Eloquent\Columns;
use Halogen\Form\Callout;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\FormState;
use Halogen\Form\Group;
use Halogen\Form\KeyValue;
use Halogen\Form\Repeater;
use Halogen\Form\Select;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\TimePicker;
use Halogen\Form\Toggle;
use Halogen\Schema\Operation;
use Halogen\Schema\Status;
use Illuminate\Support\Str;

use function Halogen\Form\field;
use function Halogen\Form\outerField;

$order = new Columns(Order::class);
$customer = new Columns(Customer::class);
$product = new Columns(Product::class);
$parcel = new Columns(Parcel::class);

return [
    'forms/expressions/1' => (new OrderResource)->form($order),
    'forms/expressions/filled' => Form::make([
        // #region forms/expressions/filled
        TextInput::make($product->sale_price)->nullable()->prefix('$'),
        DateTimePicker::make($product->sale_ends_at)
            ->visibleWhen(field($product->sale_price)->filled()),
        // #endregion forms/expressions/filled
    ]),
    'forms/expressions/text' => Form::make([
        // #region forms/expressions/text
        TextInput::make($product->sku)->label('SKU'),
        KeyValue::make($product->specifications)->visibleWhen(field($product->sku)->startsWith('AUD-')),
        // #endregion forms/expressions/text
    ]),
    'forms/expressions/2' => Form::make([
        // #region forms/expressions/2
        Select::enum($product->status),
        TextInput::make($product->stock)->required()->minValue(0),
        Toggle::make($product->featured)->visibleWhen(
            field($product->status)->eq(ProductStatus::Active)->and(field($product->stock)->gt(0)),
        ),
        // #endregion forms/expressions/2
    ]),
    'forms/expressions/or-not' => Form::make([
        // #region forms/expressions/or-not
        TextInput::make($order->shipping_country),
        Toggle::make($order->gift_wrap),
        Textarea::make($order->notes)->nullable()->visibleWhen(
            field($order->shipping_country)->eq('United States')->not()->or(field($order->gift_wrap)->isTrue()),
        ),
        // #endregion forms/expressions/or-not
    ]),
    'forms/expressions/hidden-when' => Form::make([
        // #region forms/expressions/hidden-when
        TextInput::make($product->sale_price)->nullable()->prefix('$'),
        DateTimePicker::make($product->sale_ends_at)
            ->hiddenWhen(field($product->sale_price)->blank()),
        // #endregion forms/expressions/hidden-when
    ]),
    'forms/expressions/5' => Form::make([
        // #region forms/expressions/5
        Select::enum($product->status),
        Group::make()
            ->visibleWhen(field($product->status)->eq(ProductStatus::Active))
            ->schema([
                TextInput::make($product->stock)->required()->minValue(0),
                Toggle::make($product->featured),
            ]),
        Callout::make('Running low')
            ->description('Reorder before the last units are sold.')
            ->status(Status::Warning)
            ->visibleWhen(field($product->stock)->lt(10)),
        // #endregion forms/expressions/5
    ]),
    'forms/expressions/7' => Form::make([
        // #region forms/expressions/7
        Select::enum($order->status),
        DateTimePicker::make($order->shipped_at)
            ->hiddenOn(Operation::Create)
            ->visibleWhen(field($order->status)->eq(OrderStatus::Shipped)),
        // #endregion forms/expressions/7
    ]),
    'forms/expressions/6' => Form::make([
        // #region forms/expressions/6
        Select::enum($product->status),
        Toggle::make($product->featured)
            ->visibleWhen(field($product->status)->eq(ProductStatus::Active))
            ->dehydratedWhenHidden(),
        // #endregion forms/expressions/6
    ]),
    'forms/expressions/3' => Form::make([
        // #region forms/expressions/3
        Select::enum($order->status),
        Textarea::make($order->notes)
            ->nullable()
            ->rows(3)
            ->requiredWhen(field($order->status)->eq(OrderStatus::Cancelled))
            ->helperText('Why the order was cancelled.'),
        // #endregion forms/expressions/3
    ]),
    'forms/expressions/disabled-when' => Form::make([
        // #region forms/expressions/disabled-when
        Select::enum($order->status),
        Select::enum($order->shipping_method)
            ->disabledWhen(field($order->status)->isIn([OrderStatus::Shipped, OrderStatus::Delivered])),
        // #endregion forms/expressions/disabled-when
    ]),
    'forms/expressions/live-fields-1' => Form::make([
        // #region forms/expressions/live-fields-1
        TextInput::make($order->number)->prefix('#')->required()->maxLength(20),
        Select::relationship($order->customer->name)
            ->label('Customer')
            ->searchable()
            ->required()
            ->afterStateUpdated(fn (FormState $state) => $state->set(
                $order->shipping_country,
                Customer::query()->find($state->get($order->customer_id))?->country,
            )),
        TextInput::make($order->shipping_country)->required()->maxLength(100),
        // #endregion forms/expressions/live-fields-1
    ]),
    'forms/expressions/live-fields-2' => Form::make([
        // #region forms/expressions/live-fields-2
        TextInput::make($order->number)
            ->required()
            ->liveDebounced(500)
            ->afterStateUpdated(fn (FormState $state) => $state->set(
                $order->number,
                Str::upper($state->get($order->number) ?? ''),
            )),
        // #endregion forms/expressions/live-fields-2
    ]),
    'forms/expressions/outer-field' => Form::make([
        // #region forms/expressions/outer-field
        Select::make($customer->country)->options(['Canada' => 'Canada', 'United States' => 'United States']),
        Repeater::make($customer->addresses, Address::class, fn (Columns $address): array => [
            TextInput::make($address->street)->required(),
            TextInput::make($address->postal_code)
                ->nullable()
                ->requiredWhen(outerField($customer->country)->eq('United States')),
        ]),
        // #endregion forms/expressions/outer-field
    ]),
    'forms/expressions/live-state' => Form::make([
        // #region forms/expressions/live-state
        TextInput::make($order->shipping_country)
            ->required()
            ->liveOnBlur()
            ->afterStateUpdated(function (FormState $state) use ($order): void {
                $country = $state->get($order->shipping_country);
                $isAbroad = $country !== null && $country !== 'United States';
                $state->setOptions($order->shipping_method, $isAbroad
                    ? ['standard' => 'Standard']
                    : ['standard' => 'Standard', 'express' => 'Express', 'pickup' => 'Pickup']);
                $state->setHidden($order->deliver_after, $isAbroad);
                $state->setDisabled($order->gift_wrap, $isAbroad);
                $state->setRequired($order->notes, $isAbroad);
            }),
        Select::enum($order->shipping_method),
        TimePicker::make($order->deliver_after),
        Toggle::make($order->gift_wrap),
        Textarea::make($order->notes)->nullable(),
        // #endregion forms/expressions/live-state
    ]),
    'forms/expressions/transforming-values-4' => Form::make([
        // #region forms/expressions/transforming-values-4
        TextInput::make($customer->email)
            ->email()
            ->required()
            ->unique()
            ->dehydrateStateUsing(fn (mixed $email): mixed => is_string($email) ? Str::lower($email) : $email),
        // #endregion forms/expressions/transforming-values-4
    ]),
    'forms/expressions/transforming-values-5' => Form::make([
        // #region forms/expressions/transforming-values-5
        TextInput::make($customer->name)
            ->required()
            ->maxLength(255)
            ->mutateDehydratedStateUsing(fn (string $name): string => Str::squish($name)),
        // #endregion forms/expressions/transforming-values-5
    ]),
    'forms/index/form-state-1' => Form::make([
        // #region forms/index/form-state-1
        TextInput::make($product->sku)
            ->label('SKU')
            ->formatStateUsing(fn (string $sku): string => Str::upper($sku)),
        // #endregion forms/index/form-state-1
    ]),
    'forms/expressions/transforming-values-7' => Form::make([
        // #region forms/expressions/transforming-values-7
        TextInput::make($parcel->weight)
            ->required()
            ->suffix('kg')
            ->formatStateUsing(fn (float $grams): float => $grams / 1000)
            ->dehydrateStateUsing(fn (mixed $kilograms): mixed => is_numeric($kilograms) ? $kilograms * 1000 : $kilograms),
        // #endregion forms/expressions/transforming-values-7
    ]),
];
