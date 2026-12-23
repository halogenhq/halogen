<?php

declare(strict_types=1);

use App\Models\Customer;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Schema\Width;

$customer = new Columns(Customer::class);

// #region resources/pages/edit-page-4
$narrow = Form::make([
    TextInput::make($customer->name)->required()->maxLength(255),
    TextInput::make($customer->email)->email()->required()->unique(),
    TextInput::make($customer->country)->required()->maxLength(100),
])->maxWidth(Width::FourXl);
// #endregion resources/pages/edit-page-4

return [
    'resources/pages/edit-page-4' => $narrow,
];
