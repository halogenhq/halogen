<?php

declare(strict_types=1);

use App\Models\Order;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Toggle;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Illuminate\Support\Facades\Auth;

$product = new Columns(Product::class);
$order = new Columns(Order::class);

return [
    'forms/toggle/1' => Form::make([
        // #region forms/toggle/1
        Toggle::make($product->featured)->helperText("Shown on the store's home page."),
        // #endregion forms/toggle/1
    ]),
    'forms/toggle/3' => Form::make([
        // #region forms/toggle/3
        Toggle::make($product->featured)->default(true),
        // #endregion forms/toggle/3
    ]),
    'forms/toggle/4' => Form::make([
        // #region forms/toggle/4
        // An admin's new product goes on the home page unless they say otherwise.
        Toggle::make($product->featured)->defaultUsing(fn (): bool => Auth::user()?->isAdmin() ?? false),
        // #endregion forms/toggle/4
    ]),
    'forms/toggle/5' => Form::make([
        // #region forms/toggle/5
        Toggle::make($product->featured)->onIcon(Icon::Star)->offIcon(Icon::StarOff),
        // #endregion forms/toggle/5
    ]),
    'forms/toggle/6' => Form::make([
        // #region forms/toggle/6
        Toggle::make($product->featured)->onColor(Color::Success)->offColor(Color::Danger),
        // #endregion forms/toggle/6
    ]),
    'forms/toggle/7' => Form::make([
        // #region forms/toggle/7
        Toggle::make($product->featured)->withoutInline(),
        // #endregion forms/toggle/7
    ]),
    'forms/toggle/accepted' => Form::make([
        // #region forms/toggle/accepted
        // The gift desk wraps every order that it takes.
        Toggle::make($order->gift_wrap)->accepted(),
        // #endregion forms/toggle/accepted
    ]),
    'forms/toggle/declined' => Form::make([
        // #region forms/toggle/declined
        // A product goes on the home page once its photos are in.
        Toggle::make($product->featured)->declined(),
        // #endregion forms/toggle/declined
    ]),
];
