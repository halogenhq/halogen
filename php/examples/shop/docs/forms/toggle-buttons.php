<?php

declare(strict_types=1);

use App\Enums\Newsletter;
use App\Enums\OrderStatus;
use App\Enums\ProductStatus;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Docs\Forms\ToggleButtons\OrderResource;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Toggle;
use Halogen\Form\ToggleButtons;
use Halogen\Schema\ActionSize;
use Halogen\Schema\Color;
use Halogen\Schema\GridDirection;
use Halogen\Schema\Icon;
use Illuminate\Support\Facades\Auth;

$order = new Columns(Order::class);
$customer = new Columns(Customer::class);
$product = new Columns(Product::class);

return [
    'forms/checkbox-list/toggle-buttons-3' => (new OrderResource)->form($order),
    'forms/checkbox-list/toggle-buttons-4' => Form::make([
        // #region forms/checkbox-list/toggle-buttons-4
        ToggleButtons::boolean($order->gift_wrap)->grouped(),
        // #endregion forms/checkbox-list/toggle-buttons-4
    ]),
    'forms/checkbox-list/toggle-buttons-dependent' => Form::make([
        // #region forms/checkbox-list/toggle-buttons-dependent
        Toggle::make($order->gift_wrap),
        // An express order leaves before anyone can wrap it.
        ToggleButtons::make($order->shipping_method)->optionsUsing(fn (string $giftWrap): array => [
            'standard' => 'Standard',
            'pickup' => 'Pickup',
            ...($giftWrap === 'true' ? [] : ['express' => 'Express']),
        ], $order->gift_wrap),
        // #endregion forms/checkbox-list/toggle-buttons-dependent
    ]),
    'forms/checkbox-list/toggle-buttons-5' => Form::make([
        // #region forms/checkbox-list/toggle-buttons-5
        ToggleButtons::enum($customer->newsletters)->multiple()->nullable()->icons(Newsletter::icons()),
        // #endregion forms/checkbox-list/toggle-buttons-5
    ]),
    'forms/checkbox-list/toggle-buttons-default' => Form::make([
        // #region forms/checkbox-list/toggle-buttons-default
        ToggleButtons::enum($product->status)->default(ProductStatus::Draft),
        // #endregion forms/checkbox-list/toggle-buttons-default
    ]),
    'forms/checkbox-list/toggle-buttons-default-with' => Form::make([
        // #region forms/checkbox-list/toggle-buttons-default-with
        ToggleButtons::enum($product->status)->defaultUsing(
            fn (): ProductStatus => Auth::user()?->isAdmin() ? ProductStatus::Active : ProductStatus::Draft,
        ),
        // #endregion forms/checkbox-list/toggle-buttons-default-with
    ]),
    'forms/checkbox-list/toggle-buttons-9' => Form::make([
        // #region forms/checkbox-list/toggle-buttons-9
        ToggleButtons::enum($order->status)->disabledOptions(OrderStatus::Delivered),
        // #endregion forms/checkbox-list/toggle-buttons-9
    ]),
    'forms/checkbox-list/toggle-buttons-6' => Form::make([
        // #region forms/checkbox-list/toggle-buttons-6
        ToggleButtons::enum($product->status)->colors([
            'draft' => Color::Gray,
            'active' => Color::Success,
            'archived' => Color::Warning,
        ]),
        // #endregion forms/checkbox-list/toggle-buttons-6
    ]),
    'forms/checkbox-list/toggle-buttons-7' => Form::make([
        // #region forms/checkbox-list/toggle-buttons-7
        ToggleButtons::enum($product->status)->icons([
            'draft' => Icon::Pencil,
            'active' => Icon::CircleCheck,
            'archived' => Icon::Archive,
        ]),
        // #endregion forms/checkbox-list/toggle-buttons-7
    ]),
    'forms/checkbox-list/toggle-buttons-8' => Form::make([
        // #region forms/checkbox-list/toggle-buttons-8
        ToggleButtons::enum($customer->newsletters)
            ->multiple()
            ->nullable()
            ->icons(Newsletter::icons())
            ->tooltips(Newsletter::descriptions())
            ->hiddenButtonLabels(),
        // #endregion forms/checkbox-list/toggle-buttons-8
    ]),
    'forms/checkbox-list/toggle-buttons-13' => Form::make([
        // #region forms/checkbox-list/toggle-buttons-13
        ToggleButtons::enum($product->status)->size(ActionSize::Lg),
        // #endregion forms/checkbox-list/toggle-buttons-13
    ]),
    'forms/checkbox-list/toggle-buttons-10' => Form::make([
        // #region forms/checkbox-list/toggle-buttons-10
        ToggleButtons::enum($product->status)->grouped(),
        // #endregion forms/checkbox-list/toggle-buttons-10
    ]),
    'forms/checkbox-list/toggle-buttons-14' => Form::make([
        // #region forms/checkbox-list/toggle-buttons-14
        ToggleButtons::enum($product->status)->fullWidth(),
        // #endregion forms/checkbox-list/toggle-buttons-14
    ]),
    'forms/checkbox-list/toggle-buttons-11' => Form::make([
        // #region forms/checkbox-list/toggle-buttons-11
        ToggleButtons::enum($order->status)->columns(2),
        // #endregion forms/checkbox-list/toggle-buttons-11
    ]),
    'forms/checkbox-list/toggle-buttons-12' => Form::make([
        // #region forms/checkbox-list/toggle-buttons-12
        ToggleButtons::enum($order->status)->columns(2)->gridDirection(GridDirection::Column),
        // #endregion forms/checkbox-list/toggle-buttons-12
    ]),
];
