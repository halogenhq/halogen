<?php

declare(strict_types=1);

namespace Halogen\Signature\Tests;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Signature\Signature;

final class Receipt
{
    public static function signature(): Signature
    {
        return Signature::make('receipt')->label('Received by')->statement('I received the parcels in good order.')->clearableFor('clearSignature');
    }

    /** @param Columns<Delivery>|Columns<Parcel>|Columns<Crate> $carried */
    public static function form(Columns $carried): Form
    {
        return Form::make([
            TextInput::make($carried->title)->required(),
            self::signature()->field($carried->input('receipt')),
        ]);
    }
}
