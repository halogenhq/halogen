<?php

declare(strict_types=1);

use App\Models\Customer;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;

$customer = new Columns(Customer::class);
$product = new Columns(Product::class);

return [
    'forms/index/2' => Form::make([
        // #region forms/index/2
        TextInput::make($customer->name)->required()->maxLength(255),
        TextInput::make($customer->email)->email()->required()->unique(),
        TextInput::make($customer->phone)->tel()->nullable()->maxLength(32),
        TextInput::make($customer->country)->required()->maxLength(100),
        // #endregion forms/index/2
    ]),
];
