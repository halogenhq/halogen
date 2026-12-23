<?php

declare(strict_types=1);

use App\Models\Customer;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\PhoneInput;
use Halogen\Schema\Autocomplete;
use Halogen\Schema\PhoneFormat;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$customer = new Columns(Customer::class);

return [
    'forms/phone-input/1' => Form::make([
        // #region forms/phone-input/1
        PhoneInput::make($customer->phone)->nullable()->defaultCountry('US'),
        // #endregion forms/phone-input/1
    ]),
    'forms/phone-input/only' => Form::make([
        // #region forms/phone-input/only
        PhoneInput::make($customer->phone)->nullable()->defaultCountry('US')->only('US', 'CA', 'GB'),
        // #endregion forms/phone-input/only
    ]),
    'forms/phone-input/national' => Form::make([
        // #region forms/phone-input/national
        PhoneInput::make($customer->phone)->nullable()->defaultCountry('US')->format(PhoneFormat::National),
        // #endregion forms/phone-input/national
    ]),
    'forms/phone-input/autocomplete' => Form::make([
        // #region forms/phone-input/autocomplete
        PhoneInput::make($customer->phone)->nullable()->defaultCountry('US')->autocomplete(Autocomplete::Off),
        // #endregion forms/phone-input/autocomplete
    ]),
    'tables/text-column/text-formatting-phone' => Table::make([
        // #region tables/text-column/text-formatting-phone
        TextColumn::make($customer->phone)->phone(),
        // #endregion tables/text-column/text-formatting-phone
    ]),
];
