<?php

declare(strict_types=1);

use App\Models\Order;
use App\Models\Product;
use Docs\Forms\NormalizeSku;
use Docs\Forms\UseCustomerCountry;
use Halogen\Action\ClientAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\Actions;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Schema\Derive;
use Halogen\Schema\Icon;

use function Halogen\Form\field;

$order = new Columns(Order::class);
$product = new Columns(Product::class);

return [
    'forms/field-basics/form-actions-5' => Form::make([
        // #region forms/field-basics/form-actions-5
        TextInput::make($product->sku)->suffixAction(
            ClientAction::copy('Copy SKU', $product->sku)->icon(Icon::Copy),
        ),
        // #endregion forms/field-basics/form-actions-5
    ]),
    'forms/field-basics/form-actions-4' => Form::make([
        // #region forms/field-basics/form-actions-4
        TextInput::make($product->name)->required(),
        TextInput::make($product->slug)->required()->hintAction(
            ClientAction::set('Generate from name', $product->slug, $product->name, Derive::Slug)->link(),
        ),
        // #endregion forms/field-basics/form-actions-4
    ]),
    'forms/text-input/23' => Form::make([
        // #region forms/text-input/23
        TextInput::make($product->name)->required(),
        TextInput::make($product->slug)->required()->suffixAction(
            ClientAction::set('Generate from name', $product->slug, $product->name, Derive::Slug)
                ->icon(Icon::WandSparkles),
        ),
        // #endregion forms/text-input/23
    ]),
    'forms/field-basics/30' => Form::make([
        // #region forms/field-basics/30
        TextInput::make($product->sku)->prefixAction(ClientAction::copy('Copy SKU', $product->sku)),
        // #endregion forms/field-basics/30
    ]),
    'forms/field-basics/form-actions-2' => Form::make([
        Select::relationship($order->customer->name)->label('Customer')->required(),
        // #region forms/field-basics/form-actions-2
        TextInput::make($order->shipping_country)
            ->required()
            ->maxLength(100)
            ->suffixAction(UseCustomerCountry::class),
        // #endregion forms/field-basics/form-actions-2
    ]),
    'forms/field-basics/29' => Form::make([
        // #region forms/field-basics/29
        Select::relationship($order->customer->name)->label('Customer')->required(),
        TextInput::make($order->shipping_country)->hintAction(UseCustomerCountry::class),
        // #endregion forms/field-basics/29
    ]),
    'forms/text-input/22' => Form::make([
        // #region forms/text-input/22
        TextInput::make($product->sku)->prefixAction(NormalizeSku::class),
        // #endregion forms/text-input/22
    ]),
    'forms/field-basics/form-actions-3' => Form::make([
        // #region forms/field-basics/form-actions-3
        TextInput::make($order->number)->required(),
        Select::relationship($order->customer->name)->label('Customer')->required(),
        TextInput::make($order->shipping_country)->required(),
        Actions::make([
            UseCustomerCountry::class,
            ClientAction::copy('Copy order number', $order->number),
        ]),
        // #endregion forms/field-basics/form-actions-3
    ]),
    'forms/form-actions/columns' => (function () use ($order): Form {
        // #region forms/form-actions/columns
        return Form::make([
            TextInput::make($order->number)->columnSpan(1),
            Actions::make([ClientAction::copy('Copy order number', $order->number)])
                ->columnSpan(1)
                ->columnStart(2)
                ->columnOrder(1),
        ])->columns(2);
        // #endregion forms/form-actions/columns
    })(),
    'forms/form-actions/visibility' => Form::make([
        Select::relationship($order->customer->name)->label('Customer')->required(),
        TextInput::make($order->shipping_country)->required(),
        // #region forms/form-actions/visibility
        Actions::make([UseCustomerCountry::class])
            ->visibleWhen(field($order->customer_id)->filled()),
        // #endregion forms/form-actions/visibility
    ]),
];
