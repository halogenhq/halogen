<?php

declare(strict_types=1);

use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Form\Checkbox;
use Halogen\Form\Form;
use Halogen\Form\Toggle;
use Illuminate\Support\Facades\Auth;

$order = new Columns(Order::class);

return [
    'forms/toggle/checkbox-1' => Form::make([
        // #region forms/toggle/checkbox-1
        Checkbox::make($order->gift_wrap)->helperText('Ships without its prices on the packing slip.'),
        // #endregion forms/toggle/checkbox-1
    ]),
    'forms/toggle/checkbox-3' => Form::make([
        // #region forms/toggle/checkbox-3
        Checkbox::make($order->gift_wrap)->default(true),
        // #endregion forms/toggle/checkbox-3
    ]),
    'forms/toggle/checkbox-default-with' => Form::make([
        // #region forms/toggle/checkbox-default-with
        // The owner enters the gift orders that come by phone.
        Checkbox::make($order->gift_wrap)->defaultUsing(fn (): bool => Auth::user()?->isAdmin() ?? false),
        // #endregion forms/toggle/checkbox-default-with
    ]),
    'forms/toggle/checkbox-4' => Form::make([
        // #region forms/toggle/checkbox-4
        Checkbox::make($order->input('refunded'))->label("The customer's payment is refunded")->accepted(),
        // #endregion forms/toggle/checkbox-4
    ]),
    'forms/toggle/checkbox-declined' => Form::make([
        // #region forms/toggle/checkbox-declined
        Checkbox::make($order->input('dispatched'))->label('The parcel has left the warehouse')->declined(),
        // #endregion forms/toggle/checkbox-declined
    ]),
];
