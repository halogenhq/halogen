<?php

declare(strict_types=1);

use App\Enums\ShippingMethod;
use App\Models\Order;
use Docs\Forms\Radio\OrderResource;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Radio;
use Halogen\Form\Select;
use Halogen\Schema\GridDirection;
use Illuminate\Support\Facades\Auth;

$order = new Columns(Order::class);

return [
    'forms/checkbox-list/radio-3' => (new OrderResource)->form($order),
    'forms/checkbox-list/radio-4' => Form::make([
        // #region forms/checkbox-list/radio-4
        Radio::enum($order->shipping_method),
        // #endregion forms/checkbox-list/radio-4
    ]),
    'forms/checkbox-list/radio-5' => Form::make([
        // #region forms/checkbox-list/radio-5
        Radio::boolean($order->gift_wrap)->label('Gift wrap')->inline(),
        // #endregion forms/checkbox-list/radio-5
    ]),
    'forms/checkbox-list/radio-dependent' => Form::make([
        // #region forms/checkbox-list/radio-dependent
        Select::make($order->shipping_country)->options(['Canada' => 'Canada', 'United States' => 'United States']),
        // A customer collects an order from the counter in New York.
        Radio::make($order->shipping_method)->optionsUsing(fn (string $country): array => [
            'standard' => 'Standard',
            'express' => 'Express',
            ...($country === 'United States' ? ['pickup' => 'Pickup'] : []),
        ], $order->shipping_country),
        // #endregion forms/checkbox-list/radio-dependent
    ]),
    'forms/checkbox-list/radio-default' => Form::make([
        // #region forms/checkbox-list/radio-default
        Radio::enum($order->shipping_method)->default(ShippingMethod::Standard),
        // #endregion forms/checkbox-list/radio-default
    ]),
    'forms/checkbox-list/radio-6' => Form::make([
        // #region forms/checkbox-list/radio-6
        Radio::enum($order->shipping_method)->defaultUsing(
            fn (): ShippingMethod => Auth::user()?->isAdmin() ? ShippingMethod::Standard : ShippingMethod::Pickup,
        ),
        // #endregion forms/checkbox-list/radio-6
    ]),
    'forms/checkbox-list/radio-7' => Form::make([
        // #region forms/checkbox-list/radio-7
        Radio::enum($order->shipping_method)->descriptions([
            'standard' => '3 to 5 business days.',
            'express' => 'The next business day, for orders placed by 2 pm.',
            'pickup' => "The customer collects it from the shop's counter.",
        ]),
        // #endregion forms/checkbox-list/radio-7
    ]),
    'forms/checkbox-list/radio-cards' => Form::make([
        // #region forms/checkbox-list/radio-cards
        Radio::enum($order->shipping_method)
            ->descriptions(ShippingMethod::descriptions())
            ->cards()
            ->icons(ShippingMethod::icons()),
        // #endregion forms/checkbox-list/radio-cards
    ]),
    'forms/checkbox-list/radio-8' => Form::make([
        // #region forms/checkbox-list/radio-8
        Radio::enum($order->shipping_method)->disabledOptions(ShippingMethod::Pickup),
        // #endregion forms/checkbox-list/radio-8
    ]),
    'forms/checkbox-list/radio-9' => Form::make([
        // #region forms/checkbox-list/radio-9
        Radio::enum($order->shipping_method)->inline(),
        // #endregion forms/checkbox-list/radio-9
    ]),
    'forms/checkbox-list/radio-10' => Form::make([
        // #region forms/checkbox-list/radio-10
        Radio::enum($order->status)->columns(2),
        // #endregion forms/checkbox-list/radio-10
    ]),
    'forms/checkbox-list/radio-11' => Form::make([
        // #region forms/checkbox-list/radio-11
        Radio::enum($order->status)->columns(2)->gridDirection(GridDirection::Column),
        // #endregion forms/checkbox-list/radio-11
    ]),
];
