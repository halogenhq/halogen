<?php

declare(strict_types=1);

use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\TextInput;

$order = new Columns(Order::class);

return [
    'panels/languages/time-zones-3' => Form::make([
        // #region panels/languages/time-zones-3
        DateTimePicker::make($order->placed_at)->timezone('America/New_York')->required(),
        // #endregion panels/languages/time-zones-3
    ]),
    'panels/languages/time-zones-7' => Form::make([
        // #region panels/languages/time-zones-7
        TextInput::make($order->total)->money('USD')->required(),
        // #endregion panels/languages/time-zones-7
    ]),
];
