<?php

declare(strict_types=1);

use App\Models\Order;
use Docs\Models\Listing;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\Schema\Derive;
use Illuminate\Support\Facades\Auth;

$order = new Columns(Order::class);
$listing = new Columns(Listing::class);

return [
    'forms/text-input/textarea-1' => Form::make([
        // #region forms/text-input/textarea-1
        Textarea::make($order->notes)->nullable(),
        // #endregion forms/text-input/textarea-1
    ]),
    'forms/text-input/textarea-3' => Form::make([
        // #region forms/text-input/textarea-3
        Textarea::make($order->notes)->nullable()->rows(5),
        // #endregion forms/text-input/textarea-3
    ]),
    'forms/text-input/textarea-4' => Form::make([
        // #region forms/text-input/textarea-4
        Textarea::make($order->notes)->nullable()->rows(2)->autosize(),
        // #endregion forms/text-input/textarea-4
    ]),
    'forms/text-input/textarea-5' => Form::make([
        // #region forms/text-input/textarea-5
        Textarea::make($order->notes)->nullable()->cols(40),
        // #endregion forms/text-input/textarea-5
    ]),
    'forms/text-input/textarea-6' => Form::make([
        // #region forms/text-input/textarea-6
        Textarea::make($order->notes)->nullable()->rows(12)->withoutGrammarly(),
        // #endregion forms/text-input/textarea-6
    ]),
    'forms/text-input/textarea-8' => Form::make([
        // #region forms/text-input/textarea-8
        Textarea::make($order->notes)->nullable()->withoutTrim(),
        // #endregion forms/text-input/textarea-8
    ]),
    'forms/text-input/textarea-9' => Form::make([
        // #region forms/text-input/textarea-9
        Textarea::make($order->notes)->nullable()->stripCharacters("\u{200B}"),
        // #endregion forms/text-input/textarea-9
    ]),
    'forms/text-input/textarea-10' => Form::make([
        // #region forms/text-input/textarea-10
        Textarea::make($listing->summary),
        Textarea::make($listing->search_snippet)->deriveFrom($listing->summary, Derive::Trim),
        // #endregion forms/text-input/textarea-10
    ]),
    'forms/text-input/textarea-11' => Form::make([
        // #region forms/text-input/textarea-11
        Textarea::make($order->notes)->nullable()->default('Leave at the front desk.'),
        // #endregion forms/text-input/textarea-11
    ]),
    'forms/text-input/textarea-12' => Form::make([
        // #region forms/text-input/textarea-12
        Textarea::make($order->notes)
            ->nullable()
            ->defaultUsing(fn (): string => 'Taken by '.Auth::user()?->name.' by phone.'),
        // #endregion forms/text-input/textarea-12
    ]),
];
